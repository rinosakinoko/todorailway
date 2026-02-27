要点

- Observationは「イベント発生時に即INSERT（append-only）」。segment_id/day_run_idを必須で紐づける。
- Unknownは20分で自動INSERT。ただし内部は「続行」表示でユーザー体験は壊さない。
- 再計画提案はSoft(>=10分 or Unknown×3) / Hard(>=20分→毎segment終了時)の二段階。UIは常に2択（続行／再計画採用）。
- 「このまま続行」を選んだら、次のsegment終了まで再提案しない（ただしHardは例外）。
- 再計画は「おすすめ1案」を提示、承諾でapply。apply前はPlanスナップショットとしてAutoSuggestedReplanをログ。
- 日次クローズでOutcomeを確定し、DaySummaryを作成。同期はまずサマリと定型イベントのみ。

早発は常に許容する。

---

1. 【1】現在有効、または最も近い将来に有効なScheduleをセット(起動時に自動)
   補足（実装/UX/ログ）

- 起動時処理：
  - アプリ起動時に local DB から「最も近い未完了 Schedule」を読み込み、TrainDispatcher として set。なければ「今日の新規Scheduleを提案」。
  - Observation: 起動イベントは任意で記録（デバッグ・分析用）。
- 今すぐ始めるボタン：
  - ボタン押下で schedule.start_time を now に set（Observation: UserStartedSchedule）。
  - 即時 Start → 次は【2】へ遷移。
- schedule概要一覧：
  - 表示項目：総所要時間、残作業時間、主要タスク3つ、バッファ合計、次セグメント開始時刻
  - 重要UX：視覚的に「今日終わるかどうか」が一目で分かる（赤/黄/緑）。
- 途中から始める（将来の検討）：
  - 実装は segment 単位で start_offset を与える。まずはオプション扱い。

アンチパターン：起動時に複雑な同期や重い計算を走らせると遅延する。起動は軽く、非同期で重い処理は後回し。

---

1. 【2】scheduleの中の最初のPathをセット
   補足

- Path選択ロジック：
  - schedule の next_path を pick（予定順）。
  - Observation: PathSelection を記録（Auto/Manual）。
- 「遅延の有無にかかわらず最初からスタート(早発許容)」：
  <!-- - 早発許容のフラグを持つ。早発を禁止したいタスクは flag=false。 -->
- 「遅延しているなら再計画可能」：
  - ここで Soft/Hard 判定を行い、即提案表示するかを判断。
  - 再計画は、現在element運行はしていないことが条件。
- 「時間になったらスタート（早発しない）」：
  - 実装：planned_start を respect するモード。ボタンで override 可能。
- Path概要表示：
  - 主要な要素数、合計集中時間、合計バッファ、重要タスクの3件を見せる。

観測/DB

- Observation: PathStarted / PathSelected を保存。

アンチパターン：Pathの選定ロジックを複雑にしてユーザーが理解できない表示にすること。

---

1. 【3】elementを開始する
   補足

- element開始時の振る舞い：
  - Startボタンで Observation: ElementStarted(at) をINSERT。
  - スケジューラは element.planned_start を参照し、early-allowed が false なら start を遅らせるUIを出す。
- 遅延時の選択：
  - 遅延の可能性がある場合は Soft trigger をチェックして提案表示（ただし提案は2択）。
- 早発許容の注意：
  - 早発で次に波及するバッファ調整は Plan の再評価を軽く行う（cheap re-eval）。
  - 早発早着になったら、原則後ろの計画は前倒し。

アンチパターン：element開始を自動で始めすぎて、ユーザーが状況を把握できないこと。

---

4. 【4】完了したタスクにチェックを入れる
   補足

- タスク完了操作：
  - タスク単位で Observation: TaskCompleted(task_id, at) をINSERT。タスクは segment に紐づけるのが基本。
- elementに紐づいていないグローバルタスク：
  - 実装は「global task bank」→ UIで segmentへ割当可能。MVPでは optional。
- 遅延発生時の臨時通過（スキップ）：
  - ユーザーが「スキップ」した場合は Observation: SegmentSkipped(reason_code) を追加し、紐づくタスクは未着手扱いで留置線へ移動（Observationも記録）。
- UI注意：
  - タスク完了ボタンは押しやすく、連打防止（debounce 500ms）。

アンチパターン：タスク完了を単なるチェックで済ませ、いつ押したか記録しない。→分析不能。

---

5. 【5】elementを終了する
   補足（ここが最重要な部分）

- 終了アクション（完了/臨時通過）
  - ユーザー操作で終了するとき：Observation: ElementEnded { outcome: Completed | Untouched | Skipped, at } をINSERT。
  - 「遅延ボタン(+1分 複数回可)」：
    - 短時間延長のためのUI。押下ごとに Observation: ShortDelayIncrement(minutes=+1) をINSERT（append-only）。
    - 合計延長は segment の実績延長累計として保存（再計画判定で使用）。
- 20分無操作(Unknown)：
  - タイマーが element.planned_end + 20min を超えたら AutoInferredUnknown をINSERT。画面は「計画は継続中」を表示し、次に進む（次seg開始判定は Plan のロジックに従う）。
  - Unknown は再計画トリガでは弱く扱う（ただし連続3回でSoft triggerへ寄与）。
- 早着時の臨時バッファ：
  - 早く終わったら element.actual_end を使って臨時バッファを自動挿入（UIで表示・ユーザーは承認可能）。
  - または次のsegmentを早発させることもできる。
- 遅延時のスキップ：
  - スキップの実装は「その element に紐づくタスクを留置線へ移す or 次segに移す」の2種類を用意。Observationでreason_codeを必ず残す。

要注意（ログ）

- すべての終了アクションは Observation に記録（append-only）。後でユーザーが訂正できるように、訂正イベントもObservationとして出す。

アンチパターン：20分でUnknown扱いして内部的に結果に反映させる（＝勝手に遅延扱いにする）のはNG。必ず「Unknown」として区別する。

---

6. 【6】次のelementへ
   補足

- 次へ遷移：
  - Next を開始する前に overall_delay を評価（定義は current_time − next_segment.planned_start）。
  - 再計画提案条件：
    - Soft: overall_delay >= 10min OR Unknown連続3回 → すぐに Soft 提案（2択UI）を出す。ログ: AutoSuggestedReplan(reason=soft_trigger)。
    - Hard: overall_delay >= 20min → segment 終了時に強い提案（AutoSuggestedReplan(reason=hard_trigger)）。この場合、UI文言はより警告調に。
- 「再計画を尋ねるタイミング」：
  - あなたの仕様どおり「開始から合計で20分以上ズレている場合、または単発で30分」 だが、最終設計では Soft=10 / Hard=20 を採用済み。
  - 実装：次seg開始前にトリガ判定。ユーザーの承諾があれば replanApply() を行う。

アンチパターン：提案を何度も連続で出す（de-dupe必須）。また「提案→自動適用」は必ずユーザーの承諾が必要。

---

7. 【7】【4】～【6】をelementがなくなるまで繰り返す【8】へ
   補足

- ループ実行の安定性：
  - 監視ループは idempotent(べき等性) に設計（同じ状態で何度も走っても副作用が無い）。
  - ObservationのINSERTで同一イベントが重複しないように dedupe（例えば最近同種のObservationがある場合は追加しない）。
- 例外的割り込み（臨時タスク／突発イベント）:
  - 臨時タスクは別のセグメントとして差し込み（Observation: InterruptInserted）。

アンチパターン：ループ内で大きなDBトランザクションを長時間保持すること。短いトランザクションで小刻みにcommitする。

---

8. 【8】最後のelement終了と同時にPathを外す
   補足

- Path終了アクション：
  - Observation: PathEnded(at)
  - PlanからPathをremove（内部はスナップショットを残す）。
- UI：
  - Path終了時に「本Pathのまとめ」を一行で表示（遅延合計、運休タスク数、褒めポイント）。

---

9.-11. 【9】～【11】Path繰り返し〜本日の終わり
補足

- Path間の遷移は【2】の流れを踏襲。次Pathの選定ロジックは priority と残時間を考慮して自動計算。
- Observation: PathSwitchLogged を残す。

---

12. 【11】本日のSchedule終了！お疲れ様でした。
    補足（日次クローズ・Outcome確定）

- 日次クローズ処理：
  - その日の全Observationsを取得し、セグメントごとに Outcome を算出（最後の UserMarked が最優先）。Outcome を segment_outcomes テーブルにINSERT。
  - DaySummary を作成（total_delay_minutes, total_early_recovery_minutes, unknown_count, accepted_replan_count, tasks_completed_count）。
  - Observationは保持（append-only）。将来解析用に export 可能。
- 褒め機能（UX）：
  - 明確な基準（例：締切24h前未完了数=0 → 高評価、遅延合計 <15min → Good）で文言を切り替える。
  - 褒めは行動変容に効くので必ず表示（ただし賛美は過剰にしない）。
- 同期：
  - 日次サマリを同期パイプラインへ投げる（もし同期ONなら）。

アンチパターン：日次クローズでObservationを消すこと。サマリに圧縮するのは良いが、ロウログは残すのが優先。

---

クロスカッティングな補足（実装/テスト/運用）

A. Observation の具体的な enum（参考）

- kinds: UserStartedRun, UserStartedElement, UserCompletedElement, UserUntouchedElement, UserSkippedElement, UserCompletedTask, AutoInferredUnknown, AutoSuggestedReplan, UserAcceptedReplan, UserDeclinedReplan, Correction, ShortDelayIncrement
- payload: JSON (minutes:int, reason_code:string, plan_snapshot_id:UUID 等)

B. replan の実行フロー（簡潔）

1. trigger → AutoSuggestedReplan Observation insert (payload includes candidate Plan snapshot)
2. UI shows 2-choice prompt
3. If accepted → record UserAcceptedReplan and apply Plan snapshot (save old Plan as snapshot for history)
4. If declined → record UserDeclinedReplan (no Plan change)

C. 監視ループの実装注意

- 周期は1分推奨。省電力モードやフォアグラウンド/バックグラウンド差を考慮。
- dedupe ロジック：同一 run/segment と同一 kind の AutoSuggestedReplan を直近 N 分内に再作成しない。

D. テストケース（必須）

- Unknown検出（20分放置）→ AutoInferredUnknown 発生
- Unknown 連続3回 → Soft 提案発火
- overall_delay 10/20分でSoft/Hardが正しく出る
- UserAcceptedReplan が Plan の snapshot を適用する
- 日次クローズで Outcome 作成・DaySummary生成

E. KPI とログの利活用

- 提案発生数 vs 承諾率（改善のファーストメトリクス）
- 再計画承諾後の遅延削減（効果指標）
- Unknown発生率（UX改善指標）
- 日毎の「締切24h前残作業数」→ 徹夜回数代理指標

F. 同期（将来）

- 最初は日次サマリ + イベントコード（reason_code, delay_minutes, accepted_replan_count）を同期対象にすること。自由記述はローカル専用。

G. UXメッセージの言語設計（例）

- Soft: 「少し遅れが出ています。再計画をおすすめします」→ 「このまま続行」「おすすめ：再計画して続行」
- Hard: 「遅延が20分を超えています。今日の運行が破綻する可能性が高いです」→ 同上（＝文言のみ変える）

---

最後に：アンチパターンとアンチテーゼ（率直に）

- アンチパターン1：通知だけに頼って押させようとすること。通知は補助。押されない前提で設計しろ。
  - アンチテーゼ：通知＋低摩擦の2択でしかユーザーは動かない。だから「再計画」は1タップで完了させろ。
- アンチパターン2：Observationを残さない（あるいは上書きする）。
  - アンチテーゼ：ログを残すことで改善できる。即座に小さく投資して蓄積する価値は大きい。
- アンチパターン3：複雑な選択肢を大量に見せてユーザーを迷わせる。
  - アンチテーゼ：二層（スピード／じっくり）で両方を救え。スピードは勝ち筋。

実行優先度（すぐやる順）

1. Observation enum・テーブルと append-only INSERT ロジック
2. Unknownタイマ（20分）と検知テスト
3. Soft/Hard trigger ロジック + 2択提案UI
4. Replan candidate snapshot 保存と apply ロジック
5. 日次クローズ処理と DaySummary

終わりに一言。あなたのワークフローは「現実的で導線が良い」。だが現実は容赦ない：通知も押し忘れるし、ユーザーは拒否する。だから「壊れにくさ」と「低摩擦」を両方確保すること。ここまで決めた仕様はその両立をかなり意識しているので、実装に落とせば価値を出せます。👏🙂

必要なら、上記をベースに「SQLite CREATE TABLE スキーマ」「Rust の struct/enum と疑似実装（監視ループ、Observation挿入、replanトリガ判定）」をそのまま書きます。どちらを先に出しますか？
