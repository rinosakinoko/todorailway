# Edit Session

フロント側に露出させるコマンドの入力形式をどうするか悩んでいます。
現状は以下のようにバリアントが割と多いのですが、`InitEditSession(InitOption)`のように一つのバリアントにまとめたほうがいいのか、そのままフラットなままでいいのかよくわかっていません。

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
pub enum OperationCommand {
InitDispatchSessionNextAvailable,

    EditNewTemplateSchedule,
    EditRestoreTemplateSchedule(Uuid),
    // ReEditTemplateSchedule(Uuid),
    EditNewTemplateTrainPath,
    EditRestoreTemplateTrainPath(Uuid),
    // ReEditTemplateTrainPath(Uuid),
    EditNewSchedule(DateTime<Utc>),
    EditNewScheduleFromTemplate(Uuid, NaiveDate),
    EditRestoreSchedule(Uuid),
    ReEditSchedule(Uuid),

}

ありがとうございます。
InitのあとのCommandですが、Dispatchはバリアント数が少ないのでフラットに保てていますが、Editはバリアント数が多すぎて一つにまとめるとだいぶ大変になりそうです。
編集大正琴にコマンドを分けるべきでしょうか？それともEditコマンドの直下のバリアントに編集対象を列挙してその中に詳細のコマンドをもたせるべきでしょうか？
