use uuid::Uuid;

pub struct StoreRequest {
    pub request_type: RequestType,
    // ここにリクエストの内容を定義する
}

pub enum RequestType {
    // ここにリクエストの種類を定義する
}
pub enum StoreResponse {
    // ここにレスポンスの内容を定義する
}

pub struct StoreJobId(Uuid);
