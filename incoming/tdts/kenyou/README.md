# 兼用カットとシートのタブ（issue #22）

東映アニメーション デジタルタイムシート **v2.45.0**（Windows 11 Pro 26200）で、架空の内容のシートを作って
保存・書き出したファイル。2026-12-02。

## 結論

- **[タイムシート]→[兼用カット追加] で増えるのは `timeSheets[]` の要素**（`timeTables` ではない）。
  兼用カット1つが `timeSheet` 1つで、それぞれ自分の `header`（`workSlip` を含む）・`free`・`timeTables` を持つ
- **1つの `timeSheet` の中の `timeTables` が複数になるのは、シートのタブ**（画面の `sheet1` `sheet2` … と
  その右の `+`）。`+` をダブルクリックすると「シート追加」ダイアログが出て、シート名・シート色・
  **引継ぎシート**・データ（すべて／シートデータ／補助データ／新規）を選ぶ。`timeTables[]` の並びはタブの並び、
  `name` はタブ名
- 上書き保存・名前を付けて保存では `timeSheets` も `timeTables` も増えない（何度やっても同じ）。
  「版を変えて保存」にあたるメニューは無い（[ファイル] に Tdts の保存は上書きと名前を付けての2つだけ）
- **XDTS への書き出しは、今表示しているカットの、今表示しているタブ1枚だけ**。`timeTables` は常に1つ。
  最後のタブでなくても、表示中のタブが書かれる
- 表示中のカット・タブはファイルに書かれない。開き直すと**最後のカットの最後のタブ**が表示される

つまり、複数の `timeTables` は「保存の履歴」ではなく、**ユーザーがタブとして足した別のシート**。
どれも画面で開いて編集でき、どれでも XDTS に書き出せる。「引継ぎシート」で前のタブの中身を写して始められる
ので、直し（リテイク）を別タブに作る使い方はありうるが、アプリが自動で履歴を残すわけではない。

## ファイル

| ファイル | 作り方 | `timeSheets` | 各 `timeSheet` の `timeTables`（`name`：セル） |
|---|---|---|---|
| `kenyou_0.tdts` | 新規、ACTION 欄 A 列に 1・2・3 | 1 | `sheet1`：0=1, 6=2, 12=3 |
| `kenyou_1.tdts` | 兼用カットを1つ追加、A 列に 5・6 | 2 | ① `sheet1`：1,2,3 ② `sheet1`：0=5, 8=6 |
| `kenyou_2.tdts` | もう1つ追加、A 列に 7・8 | 3 | ①② 同上 ③ `sheet1`：0=7, 4=8 |
| `kenyou_export.xdts` | `kenyou_2` の状態（3つ目のカットを表示）で [名前をつけてXdtsファイルを書き出す(ACTION欄)] | — | `timeTables` 1つ：`sheet1`：7, 8（3つ目のカット） |
| `kenyou_2_sheet2.tdts` | 3つ目のカットで `+` →「新規」で `sheet2` を足し、A 列に 9 | 3 | ③ だけ2つ：`sheet1`（7, 8）、`sheet2`（0=9） |
| `kenyou_2_sheet2_export.xdts` | 上の状態（`sheet2` を表示）で XDTS 書き出し | — | 1つ：`sheet2`（9） |
| `kenyou_2_sheet1_export.xdts` | 同じ状態で `sheet1` タブに切り替えて XDTS 書き出し | — | 1つ：`sheet1`（7, 8） |
| `kenyou_2_sheet3.tdts` | `+` →「引継ぎシート sheet2・すべて」で `sheet3` を足し、7 コマ目に 10 を足す | 3 | ③ が3つ：`sheet1`（7, 8）、`sheet2`（9）、`sheet3`（0=9, 6=10） |

`*.tdts` は「保存時に JPEG 画像を出力」が入ったまま保存した（JPEG はリポジトリに入れていない）。

## 見たこと

- 兼用カットの `timeSheet` 同士で、`header` のキーは同じ（`cut`, `episode`, `scene`, `showHeadDummy`,
  `timeTableFontColors`, `workSlip`）。今回は話数・シーン・カットを空のまま足したので値も同じ（空文字）。
  画面上部の「カット」欄には兼用カットの数だけ行が並び（`–` が3つ）、選んだ行のシートが下に出る
- 兼用カットの `timeTables[0].name` は、どのカットも `sheet1`。タブ名はカットごとに付く
- タブの `timeTable` のキーは最初のタブと同じ（`color`, `direction`, `duration`, `fields`,
  `footDummykomas`, `headDummykomas`, `name`, `operatorName`, `timeTableHeaders`）。
  「新規」で足したタブも `timeTableHeaders` は欄0〜5 そろっている。`duration` 144・ダミーコマ 24/24 も同じ
- 「引継ぎシート・すべて」で足した `sheet3` は `sheet2` のセルを写して始まる（その後の変更は `sheet3` だけ）
- ツールバーとメニューに「兼用カット追加」「兼用カット削除」「兼用カット並び順編集」「兼用カット原画・動画枚数表示」がある
- [ファイル]→[Xdtsファイルを一括で書き出す] も試したが、フォルダー選択のダイアログを操作できず（入力が
  受け付けられなかった）、**確かめていない**。複数カット・複数タブがどう書き出されるかはここで分かるかもしれない

## このクレートでの読み書き（現状）

`cargo run --example convert -- <in> <out.tdts> <out.xdts>` で：

- 8枚とも読める。`*.tdts` は TDTS に書き戻すと**バイト一致**
- `kenyou_1` / `kenyou_2` の兼用カットは、`timeSheets` ごとに1つのシートとして読まれる（正しい）
- `kenyou_2_sheet2.tdts` は「sheet 3 "sheet2": XDTS has no place for **1 earlier revision(s)**」、
  `kenyou_2_sheet3.tdts` は「**2 earlier revision(s)**」と言う。つまり今の読み方では、3つ目のカットの
  `sheet1`・`sheet2` が `sheet3` の**リビジョンとして扱われ、XDTS への変換で落ちる**。
  アプリではどのタブも同等のシートで、どれでも XDTS に書き出せるので、この扱いは実物と合わない
