import React, { useState } from "react";

export default function TrainRouteTimeline() {
  const [items, setItems] = useState([
    { id: 1, name: "name 1", focusTime: "25m", bufferTime: "5m" },
    { id: 2, name: "name 2", focusTime: "50m", bufferTime: "10m" },
  ]);

  const handleAdd = () => {
    setItems([
      ...items,
      { id: Date.now(), name: "new name", focusTime: "0m", bufferTime: "0m" },
    ]);
  };

  return (
    <div className="min-h-screen bg-teal-50 p-8">
      <div className="flex flex-col">
        {items.map((item, index) => (
          // pb-8 でカード間の隙間を作るが、線自体はこのpadding部分も貫通して伸びる
          <div key={item.id} className="relative flex pb-8">
            {/* --- 左側：路線エリア --- */}
            <div className="relative flex w-16 shrink-0 flex-col items-center">
              {/* 線本体。最初と最後の要素だけ角を丸くする */}
              <div
                className={`h-full w-5 bg-cyan-400 ${index === 0 ? "rounded-t-full" : ""} ${index === items.length - 1 ? "rounded-b-none" : ""}`}
              />
              {/* 白丸（駅）。下からの絶対位置でbuffer timeと高さを合わせる */}
              <div className="absolute bottom-12 z-10 h-4 w-4 rounded-full bg-white" />
            </div>

            {/* --- 右側：カードエリア --- */}
            <div className="flex-1 rounded-xl bg-white p-5 shadow-sm">
              <h2 className="mb-4 text-xl font-medium">{item.name}</h2>
              <div className="flex justify-between text-sm text-gray-700">
                <div className="flex flex-col gap-2">
                  <p>focus time: {item.focusTime}</p>
                  <p>buffer time: {item.bufferTime}</p>
                </div>
                <div>
                  <p>tasks</p>
                </div>
              </div>
            </div>
          </div>
        ))}

        {/* --- 追加ボタンエリア --- */}
        <div className="relative flex">
          <div className="flex w-16 shrink-0 flex-col items-center">
            {/* ボタンを囲む枠。image_325909.png のようなデザインを再現 */}
            <button
              onClick={handleAdd}
              className="z-10 flex h-8 w-8 items-center justify-center rounded-lg border-[3px] border-cyan-400 bg-white text-xl font-bold text-cyan-400 transition-colors hover:bg-cyan-50"
            >
              +
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

export function TrainRouteTimeline2() {
  const [items, setItems] = useState([
    { id: 1, name: "name 1", focusTime: "25m", bufferTime: "5m" },
    { id: 2, name: "name 2", focusTime: "50m", bufferTime: "10m" },
  ]);
  const handleAdd = () => {
    setItems([
      ...items,
      { id: Date.now(), name: "new name", focusTime: "0m", bufferTime: "0m" },
    ]);
  };

  return (
    <div className="min-h-screen bg-teal-50 p-8">
      <div className="flex flex-col">
        {items.map((item, index) => (
          // 【ポイント1】行のラッパーには margin も padding も設定しない
          <div key={item.id} className="relative flex">
            {/* --- 左側：路線エリア --- */}
            <div className="relative flex w-16 shrink-0 flex-col items-center">
              {/* h-full により、右側の「カード＋pb-8」の高さ分まで完全に線が伸び切る */}
              <div
                className={`h-full w-5 bg-cyan-400 ${index === 0 ? "rounded-t-full" : ""} ${index === items.length - 1 ? "rounded-b-none" : ""}`}
              />

              {/* 【ポイント2】白丸の配置
                  pb-8 (32px) 分の余白が下にあるため、bottom-12 程度に設定すると
                  ちょうどカードの下部（buffer time付近）に白丸が来ます */}
              <div className="absolute bottom-12 z-10 h-4 w-4 rounded-full bg-white" />
            </div>

            {/* --- 右側：カードエリア --- */}
            {/* 【ポイント3】ここで pb-8 を設定し、次のカードとの隙間を作る */}
            <div className="flex-1 pb-8">
              <div className="rounded-xl bg-white p-5 shadow-sm">
                <h2 className="mb-4 text-xl font-medium">{item.name}</h2>
                <div className="flex justify-between text-sm text-gray-700">
                  <div className="flex flex-col gap-2">
                    <p>focus time: {item.focusTime}</p>
                    <p>buffer time: {item.bufferTime}</p>
                  </div>
                  <div>
                    <p>tasks</p>
                  </div>
                </div>
              </div>
            </div>
          </div>
        ))}

        {/* --- 追加ボタンエリア --- */}
        {/* ここも隙間なく線を繋げるため、同じ構造にします */}
        <div className="relative flex">
          <div className="relative flex w-16 shrink-0 flex-col items-center">
            {/* 上の要素から繋がる線（ボタンの中心で止める場合は高さを半分にするなど調整） */}
            <div className="absolute top-0 h-1/2 w-5 rounded-b-full bg-cyan-400" />

            <button
              onClick={handleAdd}
              className="relative z-10 mt-4 flex h-8 w-8 items-center justify-center rounded-lg border-[3px] border-cyan-400 bg-white text-xl font-bold text-cyan-400"
            >
              +
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

export function TrainRouteTimeline3() {
  const [items, setItems] = useState([
    { id: 1, name: "name 1", focusTime: "25m", bufferTime: "5m" },
    { id: 2, name: "name 2", focusTime: "50m", bufferTime: "10m" },
  ]);
  const handleAdd = () => {
    setItems([
      ...items,
      { id: Date.now(), name: "new name", focusTime: "0m", bufferTime: "0m" },
    ]);
  };

  return (
    <div className="flex flex-col gap-8 bg-teal-50 p-8">
      {items.map((item, index) => (
        <div key={item.id} className="relative">
          {/* --- 線と白丸（最前面レイヤー） --- */}
          {/* 【変更点】全てのカードで top-0 から -bottom-8 まで線を貫通させる */}
          <div
            className={`absolute -bottom-8 left-8 z-10 w-5 bg-cyan-400 ${index === 0 ? "-top-10 rounded-t-full" : "top-0"}`}
          />
          <div className="absolute bottom-4 left-8 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />

          {/* --- カード（ベースレイヤー） --- */}
          <div className="relative z-0 w-full rounded-xl bg-white p-5 pl-20 shadow-sm">
            <h2 className="mb-4 text-xl font-medium">{item.name}</h2>
            <div className="pb-2 text-sm text-gray-700">
              <p>focus time: {item.focusTime}</p>
              <p>buffer time: {item.bufferTime}</p>
            </div>
          </div>
        </div>
      ))}

      {/* --- 追加ボタンエリア --- */}
      {/* gap-8 のフローにそのまま乗せて配置。少し高さを確保する */}
      <div className="relative h-12">
        <button
          className="absolute -top-2 left-5.5 z-20 flex h-8 w-8 items-center justify-center rounded-lg border-[3px] border-cyan-400 bg-white text-xl font-bold text-cyan-400 transition-colors hover:bg-cyan-50"
          onClick={handleAdd}
        >
          +
        </button>
      </div>
    </div>
  );
}
