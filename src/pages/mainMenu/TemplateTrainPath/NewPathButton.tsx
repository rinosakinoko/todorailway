import { useState } from "react";
import { OperationMutation } from "../../../backend/useToDoRailway";

import Modal from "react-modal";

import { TrainType } from "../../../bindings/type";
import {
  deriveTrainTypeColor,
  TrainTypeSelect,
} from "../../../utils/trainTypes";

export function NewPathButton({
  mutation,
  isEmpty,
}: {
  mutation: OperationMutation;
  isEmpty: boolean;
}) {
  type NewPathInfo = {
    name: string;
    trainType: TrainType;
  };
  const [isOpen, setIsOpen] = useState(false);
  const [nameEmptyError, setNameEmptyError] = useState(false);
  const [newPathInfo, setNewPathInfo] = useState<NewPathInfo>({
    name: "",
    trainType: "local",
  });
  return (
    <>
      <div className="flex w-full flex-col items-center justify-center">
        {isOpen || (
          <button
            className={`flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95 ${isEmpty ? "not-hover:animate-border-glow" : ""}`}
            onClick={() => setIsOpen(!isOpen)}
          >
            トレパステンプレートを新規作成
          </button>
        )}
      </div>
      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        overlayClassName="fixed inset-0 bg-black/50"
        className="fixed inset-0 flex items-center justify-center p-4"
      >
        <form
          className="flex w-full max-w-120 flex-col gap-16 rounded-md bg-mist-800 p-4"
          onSubmit={(e) => {
            // 学習メモ：formタグ内のtype="submit"のボタンは、クリックされると強制的にブラウザをリフレッシュしてしまう。だから、e.preventDefault();でリフレッシュを防ぐ！！
            e.preventDefault();

            if (!newPathInfo.name || newPathInfo.name.trim() === "") {
              setNameEmptyError(true);
              return;
            }
            mutation.mutate({
              kind: "editNewTemplateTrainPath",
              name: newPathInfo.name,
              train_type: newPathInfo.trainType,
            });
          }}
        >
          <div className="flex w-full flex-col gap-8">
            <div className="flex flex-col gap-2">
              <label htmlFor="trainType">種別</label>
              <TrainTypeSelect
                exclude={["extra"]}
                className={`w-20 rounded-md border-none px-2 py-1 font-bold outline-none ${deriveTrainTypeColor(newPathInfo.trainType)} `}
                id="trainType"
                value={newPathInfo.trainType}
                onChange={(trainType) =>
                  setNewPathInfo({ ...newPathInfo, trainType })
                }
              />
            </div>
            <div className="flex flex-col gap-2">
              <label htmlFor="new-template-train-path-name">名前</label>
              <input
                id="new-template-train-path-name"
                type="text"
                className={`rounded-md border-none bg-mist-700 p-2 outline-none focus:bg-mist-600 ${
                  nameEmptyError ? "bg-red-500/40" : ""
                }`}
                value={newPathInfo.name}
                onChange={(e) => {
                  if (e.target.value.length > 0) setNameEmptyError(false);
                  setNewPathInfo({
                    ...newPathInfo,
                    name: e.target.value,
                  });
                }}
              />
              {nameEmptyError && (
                <p>
                  <span className="text-sm text-red-500">
                    名前を入力してください
                  </span>
                </p>
              )}
            </div>
          </div>

          <div className="flex flex-row items-center justify-between">
            <button
              type="button"
              onClick={() => setIsOpen(false)}
              className="rounded-md bg-mist-700 px-4 py-2 transition-colors hover:bg-mist-600 active:scale-95"
            >
              キャンセル
            </button>
            <button
              type="submit"
              className="rounded-md bg-sky-600 px-4 py-2 transition-colors hover:bg-sky-500 active:scale-95"
            >
              作成
            </button>
          </div>
        </form>
      </Modal>
    </>
  );
}
