# Edit機能実装

## Why

dispatchと並ぶtodorailwayの機能のうちの1つ、dispatchで使用するscheduleの編集機能を実装することで、このアプリに必要な主要機能をすべて実装完了する。

## What

### What to DO

1. ドメイン層にて、`Draft`構造体や`Draft`構造体を編集する`CoreEditSession`を作成
2. ユースケース層で、`CoreEditSession`と`TodorailwayStore`を連携させる
   1. その際に、`TodorailwayStore`には必要となる関数を追加実装すること
   2. `DispatchSession`と`EditSession`は併存不可。どちらか一方のみのため、毎度切り替え必須。
      1. ダイレクトに切り替える方法は提供しない。毎回必ず、既存`Session`を終了(終了処理に保存処理などを走らせる(終了時には`Dispatch`,`Edit`ともにスナップショット、Draftの保存処理を走らせること。))、その後`Session`が存在しない状態から新規`Session`を立ち上げる
3. ユースケース層はプラットフォーム層が`CoreEditSession`の機能にアクセスできるAPIを提供
4. プラットフォーム層はフロント側にAPIを提供
5. フロント側はUIを提供するが、その際に`DispatchSession`と`EditSession`を明確に区別できるよう、それぞれ独立したページを設ける

### What NOT to do

- `Dispatch`関連のコードはいじらない
- フロントのUIは、とりあえずはCSSなし、または最小限何を表示しているか分かる程度に留める。
  - 細かい装飾は、`Dispatch`,`Edit`まとめてテストが完了してからにする

## Specifications

### 編集できるもの

`Draft`enumは以下の３種類のバリアントからなる。`Draft`を編集する`Session`は
それぞれを同時に編集することはできない。

- TrainPathのテンプレート
  - 時刻は持たずに時間のみ(`Duration`)
- Scheduleのテンプレート
  - 複数のTrainPathテンプレートをつなげただけのもの
  - 時刻は日付抜き(`NaiveTime`)
- Scheduleのインスタンス
  - 複数のTrainPathインスタンスとタスクを持つもの
  - 時刻は特定の日付(`DateTime<Utc>`)

> [!IMPORTANT] テンプレート・インスタンス(仮称)
> テンプレートは、時刻は日付なし、タスクの設定もなく、他の日付にも切り替えることのできるもの。そのままDispatchすることはできないため、インスタンス化が必要
> インスタンスは、特定の日時に絞った時刻を持ち、タスクの設定もある。これをDispatchする。
>
> インスタンスは、もととなったテンプレートの情報を知らない。テンプレートは作成を便利にするためだけに存在し、インスタンスが作成された後は親子関係などが保持されない。インスタンスは完全に独立したものとなる。

> [!TIP] 編集の順番
>
> 現状、`TrainPath(テンプレ) -> Schedule(テンプレ) -> Schedule(インスタンス)`を念頭に置きつつ、`TrainPath(テンプレ) -> Schedule(インスタンス)`も可とする方針。
> MVP後は`Schedule(インスタンス)`内で直接`TrainPath(インスタンス)`を作成できるようにしてもいいかもしれない。が、当面はそれはなしで。

#### DraftTemplateSchedule

- Deleted を含む → その Validated はインスタンス化不可
- ただしデータ自体は保持
- ユーザーが修正して再保存した時点で、古い内容は上書きされる

- DeletedはValidatedへの変換を許可しない
- Draft時点ではDeletedを許容する。削除するか、別のTrainPathに置き換えるか、SpaceTimeに置き換えるかの選択肢をユーザーに与えるため
- ValidatedScheduleをインスタンス化する際に、該当TrainPathがDeletedであれば、ValidatedScheduleのインスタンス化を失敗させたうえで、強制的にDraftScheduleに戻す。ユーザーに削除されたTrainPathを置き換えるか、SpaceTimeに置き換えるか、削除するかを選択させ、不正なValidatedScheduleを強制的に有効なものに変えさせる。
- すでにインスタンス化されているScheduleに関しては特に何もしない。インスタンスとTemplateの紐づけは存在しないため。

### 大まかな全体像

命名の簡潔性のため、特段区別が必要ではない場合においては、
インスタンス系を無標、テンプレート系を有標(`Template`)とする。

1. `DispatchSession`と同様に、**バックエンドが常に真実**であること
   1. `Draft`構造体はバックエンドが保持して、フロントはその写しとAvailableCommandsをReactQuery経由で保持する
   2. 基本的な構造は、`DispatchSession`と同じ思想
2. `Draft`の編集中の自動保存と完成時のバリデーション付き保存の2種類の保存を実装(関数もそれぞれで分割する)
   1. `Draft`編集中の保存は`Draft`構造体に`draft_id`/`draft_version`を付与してそのまま保存する
      1. `draft_version`は保存するたびにインクリメントする。読込み時には`draft_version`が一番大きいものを読み込む
      2. `draft_version`は10~20溜まったら、古い順から削除していく。とりあえずは`20`で様子見しよう
      3. **1文字打つたびにコマンドを送ると超高速なTauriでも負荷になるため、フロント側で Debounce（入力が止まってから送信）や onBlur（フォーカスが外れたら送信）を挟んで通信を間引く。**
   2. バリデーション付き保存
      1. (インスタンスScheduleの場合)`Draft`の編集が完了したら、`Validated`構造体のコンストラクタ経由でバリデーションを行う
      2. (テンプレートTrainPath,Scheduleの場合)`Draft`の編集が完了したら、`Validated`構造体に準ずるものコンストラクタ経由でバリデーションを行う
         1. `Validated`構造体から、インスタンスでは必要だが、テンプレートでは必要ない機能を削ぎ落としたもの

#### DraftId, DraftVersionIdについて

- 初回作成のDraft構造体は、TrainPathId, ScheduleIdは持たない
- バリデーションが済んだら、TemplateTrainPathId, TemplateScheduleId, ScheduleIdを発行したValidated構造体を作成して、Draft構造体は破棄
- バリデーション済みのものを再度編集する際は、TemplateTrainPathIdなどは保持したまま、DraftId,DraftVersionIdを新規に付与する。
- そして、TemplateTrainPathIdをもともと保持しているDraftをバリデーションする場合は、TemplateTrainPathIdはそのまま使用する。
- 注意点として、インスタンスScheduleは新規作成時、Versionを1として、それ以降既存のものを編集するたびにVersionをインクリメントすること。
  - これはDispatchの途中で編集しても実績などの整合性を保つための対策。
  - Templateはインスタンスの作成を便利にするためのツールなのでそこまで神経質にならなくて良い。
    - TemplateはUpsertだが、インスタンスはInsert

#### 編集中のバリデーションとUXの両立について

- 編集中に行うバリデーションは最小限に留めるよう、なるべく型で制限する。**インラインバリデーション(って言うのかしらんけど...)は原則認めない**。 Rust使いなら、型で制限せよ。
  - 例えば、`timeline_element`の`start_time`, `end_time`は逆転したりなどが起こりうるので、そもそもそれが起こらないように、`timeline_element`は0以上の整数(minutesとして)`duration`のみを保持することにする
    - インスタンススケジュールやテンプレートスケジュールが最初に開始時刻を固定するので、それを見て計算する方式。
    - よって、`TrainPath`のテンプレートは、**時刻は持たずに時間のみ持つ**状態にする
  - `TrainType`や`SegmentId`などは可能な選択肢を列挙してプルダウンから選ばせる形式にする
  - `TimelineElement`は、毎度必ず`Segment`と`Buffer`をセットで作成する
  - ただし、「scheduleは一つにつき24時間以内」などの、どうしても型だけで表現できないタイプのドメインルール違反は画面に警告として表示しておくなどの措置は必要と思われる。
    - ただし警告に留めること。拒否するのは保存の際のバリデーションでのみ。
      - このままじゃ保存できないってことをユーザーに伝えるだけで足る。無理に強制しようとするとUXが死ぬので。
- 保存時のバリデーションは、「必要なフィールドが抜けている場合」「保存しようとしたスケジュールと時刻が競合するものが存在する場合(インスタンススケジュールのみ)」程度に留める

## Impliment

### Phase1: Core

#### 型定義

##### `struct CoreEditSession`

- 現状のenumを見て、Sessionは、AvailableCommandsをEngine側に返却する
  - 原則として、各フィールドを変更する関数と、確定保存(バリデーション)
    - フィールド変更関数の返り値は、`draft`保存要求。
    - 確定保存関数の返り値は`validated`構造体
- 操作ごとに、永続化要求をEngine側に返却する
  - `draft`保存要求はそのまま`draft`を投げるだけ
  - 完了保存要求はバリデーションをしたうえで成功したら`validated`で返却する
    - 失敗したら`ValidationError`を返す。

```Rust

struct CoreEditSession {draft: Draft}


enum Draft {
    RawSchedule(DraftRawSchedule)
    TemplateSchedule( DraftTemplateSchedule)
    TemplateTrainPath(DraftTemplateTrainPath)
}

struct DraftId(Uuid)

struct DraftVersionId(u64)

```

### Phase2: Engine

### Phase3: Platform

### Phase4: UI

## Tests

### ざっくりイメージ

- 正常系 (編集完了): 適切な Draft を渡すと、完成形の型にパースされ、IO層（インメモリmock）に正しく永続化されること。
- 異常系 (バリデーション落ち): 不適切な Draft を渡すと、ユースケース層が ValidationError を返し、IO層への保存（副作用）が一切発生しないこと。

- 正常系 (状態の蓄積): 連続して送られてくる「フィールド更新コマンド」によって、バックエンドのDraft構造体が意図通りに変形・成長していくか（状態遷移）を検証する。
- 異常系 (不正コマンドの遮断): 現在のDraftの状態に対して、矛盾するコマンド（例: 存在しない配列インデックスへの更新）が届いた際、エラーを返して既存のDraftを汚染させないかを検証する。

## Test Cases and DoD

検討中

## その他参照

### Geminiが教えてくれた、おすすめのデータ入力UIライブラリ

- React Hook Form (フォーム管理):
  - 非制御（Uncontrolled）ベースのため、複雑な構造体でもタイピング時の再レンダリングが発生せず超軽量。
  - dot notation によるネスト構造の更新や、useFieldArray による動的な配列（リスト）の追加・削除が数行で実装可能。
- Zod (フロント側検証):
  - React Hook Form と公式リゾルバーで完全統合。Rustから出力された型とスキーマを一致させ、送信前のリアルタイムなフィードバックを担当。
- shadcn/ui + Radix UI (UIコンポーネント):
  - Tailwind CSS v4 のパワーをそのまま活かせる、自由度の高いコンポーネント集。
  - React Hook Form と組み合わせるためのフォームラッパーが標準装備されており、アクセシビリティも抜群。
