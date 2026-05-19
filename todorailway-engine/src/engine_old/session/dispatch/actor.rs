use todorailway_core::dispatch_session::CoreDispatchSession;
use tokio::sync::mpsc;

use crate::engine_old::session::dispatch::message::{DispatchRequest, RequestType};

pub(crate) struct DispatchActor {
    core: CoreDispatchSession,
    rx: mpsc::Receiver<DispatchRequest>,
}

impl DispatchActor {
    pub(crate) fn new(core: CoreDispatchSession, rx: mpsc::Receiver<DispatchRequest>) -> Self {
        Self { core, rx }
    }

    pub(crate) async fn run_loop(&mut self) {
        // こちらが何らかの処理をしているときに、tx.send()された場合は、tx側はスリープして待機してもらう。whileループが回ってきて、rx.recv()で受信するまで待っててねってこと。これによってコマンドの直列化を行っているのだ。そして、rx.rexv()がNoneを返すのは、tx側が全てドロップされたとき。つまり、DispatchHandlerが全てドロップされたとき。これは、セッションが終了したことを意味する。なので、セッションが終了したらこのループも終わるようになっている。
        tracing::info!("DispatchActor: run_loopを開始します。");
        while let Some(request) = self.rx.recv().await {
            match request.request_type {
                RequestType::Start { now } => {
                    let res = self.core.start(now);
                    let _ = request.res_tx.send(res);
                    // send失敗 = 受信側がドロップしている = セッションが終了している。なので、失敗しても特に何もしない。
                }
                RequestType::Next { now } => {
                    let res = self.core.next(now);
                    let _ = request.res_tx.send(res);
                }
                RequestType::CompleteTask { task_id, now } => {
                    let res = self.core.complete_task(task_id, now);
                    let _ = request.res_tx.send(res);
                }
            }
        }
        tracing::info!("DispatchActor: rx.recv()がNoneを返したので、ループを終了します。");
    }
}
