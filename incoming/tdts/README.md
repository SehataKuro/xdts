# 東映アニメーション デジタルタイムシート v2.45.0（Windows）の保存と書き出し

issue #14 のためのファイル。架空の内容のシートを作り、TDTS で保存し、XDTS に2通りで書き出した。

- 版：**東映アニメーション デジタルタイムシート v2.45.0**（Windows 11 Pro 26200）
- `tdts_action_and_cell.tdts`：ACTION 欄と CELL 欄の両方にセルがあるシート（TDTS、JPEG 出力も付く設定のまま保存）
- `tdts_export_action.xdts`：同じシートの [ファイル]→[名前をつけて Xdts ファイルを書き出す(ACTION欄)]
- `tdts_export_cell.xdts`：同じシートの同（CELL欄）

## 作った内容

- ACTION 欄 A 列にセル番号、Amask 列に × 1つ、CELL 欄 a 列にセル番号、SOUND・CAM 欄は空
- アプリが前のコマから自動で番号を振るため、ACTION 欄 A 列は 1〜15 に伸びている

## 分かったこと

### 欄の番号（TDTS の中）

`timeTableHeaders` に欄0〜5 が常に並ぶ（列名は空でも項目は出る）。

| fieldId | 画面の欄 | 列名 |
|---|---|---|
| 0 | ACTION | `A`, `Amask` |
| 1 | （画面に無し） | `""` |
| 2 | （画面に無し） | `""` |
| 3 | SOUND | `S1`, `S2` |
| **4** | **CELL（動画欄）** | `a`〜`g` |
| 5 | CAM | `1`, `2` |

**CELL 欄が欄4であることは実物で確かめられた**（これまで remaping / DiTiS の記述だけが根拠だった）。
ACTION 欄と CELL 欄の両方に値があるシートは、欄0 と欄4 の2つの `fields` 要素として保存される。

### XDTS に書き出すと欄番号は 0 に移る

ACTION 欄・CELL 欄のどちらを書き出しても、**中身は `fieldId` 0 として書かれる**
（`tdts_export_cell.xdts` の a〜g は欄0）。`timeTableHeaders` には欄0・3・5 が残り、
CAM の列名は TDTS の `1`,`2` ではなく **`CAM1`,`CAM2`** になる。

### version

- TDTS（保存）：**`"version": 10`**
- XDTS（書き出し）：**`"version": 10`**

つまり **10 は実際に使われている番号**で、CSP が（カメラ情報があっても）5 を書いているのは
古い CSP との互換のため、という読みが強まる（FORMATS.md「読み戻し」）。
ただし今回のシートには**カメラの値を入れられなかった**ので、「カメラ情報を含むシート」での
確認としては不完全（CAM 欄への入力方法に辿り着けなかった）。

### 整形

TDTS・XDTS とも、字下げ4・`": "`（コロンの後に空白）・**末尾に改行あり**・LF・BOM 無し。
CSP の XDTS（字下げ無し・空白無し・末尾改行無し）とは別物。

### CSP に無いキー

- 直下：`free`
- `timeTables[]`：`footDummykomas`, `headDummykomas`
- `data[]`：**`fontColorId`**
- TDTS の `header` には `workSlip`（下記）、`timeTableFontColors`、`showHeadDummy` など

### 作業伝票（workSlip）の形

空のまま保存したものだが、形は分かる。`timeSheets[].header.workSlip`：

```json
{
  "memo": "",
  "processes": [ { "assistant": "", "chief": "", "director": "", "free": "", "freeRole": "" }, … 3つ ],
  "works": [ { "enable": false, "tracks": [ { "artist": "", "numberOfSheets": 0 }, … ] }, … ]
}
```

担当者は `works[].tracks[].artist`、枚数は `numberOfSheets`、メモは `workSlip.memo`。
**値を入れた状態は作れていない**（画面上の入力場所に辿り着けなかった）。

### リビジョン

**同じファイルに上書き保存しても `timeTables` は増えなかった**（1つのまま）。
`timeTables` が複数になるのは「リビジョン」ではなく、[タイムシート]→[兼用カット追加] で
増える**兼用カット**らしい（メニューはあるが、今回は追加できなかった）。

### このクレートでの読み書き

- 3枚とも読める
- `tdts_action_and_cell.tdts` は TDTS に書き戻すと**バイト一致**（欄4・`fontColorId`・`workSlip`
  を含めて保てている）
- XDTS に変換すると「ダミーコマ」と「欄0以外の保った欄」が失われる、と `Sheet::losses` が言う

## 確かめていないこと

- カメラの値を入れたシートの XDTS 書き出し（CAM 欄への入力方法）
- 作業伝票に実際の担当者・枚数・メモを入れた保存
- 兼用カットを足したときの `timeTables` の並び
- version 7 と 10 の違い
