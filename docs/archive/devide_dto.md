# 構造体の責任分割

以下のような理由から、TemplateScheduleに関して、「ドメインルール」「回復用DTO」「保存用DTO」「閲覧用DTO」の4つに分割しようと考えています。しかしながら懸念点や悩みどころもあります。

## 背景

- TemplateScheduleは、ValidatedTemplateTrainPathを参照する
- DB上ではIDのみの参照だが、EditSessionで用いるDraftTemplateScheduleはその内部に不変状態を保つと言う条件でVecを用いて複数のValidatedTemplateTrainPathを所有する
- つまり、
  - DraftTemplateScheduleをDBから読み込む場合にはDraftTemplateScheduleとValidatedTemplateTrainPathの2つのテーブルからデータを取得して一つにまとめる
  - DraftTemplateScheduleをDBに書き込む場合にはDraftTemplateScheduleのテーブル1つのみに書き込む。ValidatedTemplateTrainPathの情報はDraftTemplateScheduleがIdとして持つに留める
- つまり、書き込み時と読み込み時で異なるDTOを使用する必要が出てくる
- それとフロント閲覧用のDTOも役割が違うので分割すべき。

## 懸念点や悩みどころ

- 理想は4つに分割することだがコストが重くないかと言うのが懸念。
  - しかし今回の場合は分割することに寄って得られる利益がコストを上回るように思える
- どうしても分割が必要なのはTemplateScheduleのみだが、それだけ4つに分割して他のものは分割しないとなると、ダブルスタンダード状態になって認知負荷が増す
  - かといってすべてを4つに分割するのもコストがかかるなぁと板挟みになっています。
  -
  -

## 暫定解

- TemplateScheduleは`Domain`, `PersistMap`, `RestoreMap`, `View`の4分割
- それ以外は`Domain`, `Mapping`( = (`PersistMap` + `RestoreMap`) ), `View`の3分割
- `View`と`Mapping`を一緒くたにしてしまってるのは流石にまずい気がするので...
