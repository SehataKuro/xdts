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

## 確かめていないこと（v2.45.0 の1回目）

- カメラの値を入れたシートの XDTS 書き出し（CAM 欄への入力方法）→ 下の「追加」で確かめた
- 作業伝票に実際の担当者・枚数・メモを入れた保存 → 下の「追加」で確かめた
- 兼用カットを足したときの `timeTables` の並び → `kenyou/README.md`
- version 7 と 10 の違い

---

## 追加：カメラと作業伝票（2026-12-02、同じ v2.45.0）

版は [ヘルプ]→[バージョン] で **Version 2.45.0** と確かめた（3.8.0 には上げていない）。

| ファイル | 内容 |
|---|---|
| `tdts_cam.tdts` | `tests/data/csp_5_1_5_camera2.xdts`（CSP の書き出し、架空の内容）を [Xdtsファイルを選択して読み込む(ACTION欄)] で読み込み、TDTS で保存 |
| `tdts_cam_export.xdts` | 同じシートを [名前をつけてXdtsファイルを書き出す(ACTION欄)] |
| `tdts_cam_export_cell.xdts` | 同（CELL欄） |
| `tdts_workslip.tdts` | 上のシートに作業伝票（架空の担当者・枚数・メモ）を入れて TDTS で保存 |

### CAM 欄

- **CAM 欄にはキーボードで入力できない**（セルを選んで文字を打っても、ダブルクリックしても何も入らない。
  右クリックのメニューはメモ編集・文字色・コマ挿入などで、カメラの項目は無い）。[ツール] に
  「カメラ座標情報の解像度編集」があり、カメラの値は CLIP STUDIO PAINT から来る前提らしい
- そこで CSP の書き出し（欄5 にカメラ）を読み込んだ。画面の CAM 欄に FIX・PAN のラベルと範囲の線が出る
- TDTS（`tdts_cam.tdts`）：欄5 として保存される。`timeTableHeaders` の欄5 の列名は **`1`**（CSP の「カメラ 1」ではない）
- XDTS 書き出し（`tdts_cam_export.xdts`）：
  - **`version` は 10**（読み込んだ CSP のファイルは 5）。カメラ情報を含むシートでも 10
  - 欄5 の `values` は **CSP の書き出しと完全に同じ**（`[ラベル, X, Y, 拡大率, 回転, 回転中心X, 回転中心Y]`、
    小数1桁の文字列、範囲の2コマ目からは `SYMBOL_HYPHEN`、18 コマ分）
  - 欄5 の列名は **`CAM1`**（読み込んだ「カメラ 1」は保たれない）
  - CSP の `header`（`cut`・`scene`）は書き出しに無い。直下は `free`, `timeTables`, `version`
  - 欄0 の列名（「アニメーションフォルダー」「フォルダー 1」）と `timeTables[].name`（「タイムライン1」）は保たれる
  - 欄0 の中割記号・空セル・同じセルの指定し直し（14 と 16 に `"1"`）も CSP の書き出しどおり
- **`free` は `{}`**（ACTION 欄・CELL 欄とも）。TDTS 側の `timeSheets[].free` も `{}`
- **中身の無いキー**：ACTION 欄の書き出しには無い。**CELL 欄の書き出し（`tdts_cam_export_cell.xdts`）にだけ**
  `comas`・`komas`・`tableHeader`・`tableHeaders`・`timeLineHeaders`・`timeTableData`（どれも `null`）が
  `timeTables[]` に付く。1回目の `tdts_export_cell.xdts` と同じ。CELL 欄が空のシートなので、
  CELL 欄の書き出しの `fields` は欄5 だけになり、`timeTableHeaders` は欄3・0（a〜g）・5 の順

### 作業伝票

ツールバー右の「作業伝票」ボタンでダイアログが開く。上に「原画」「動画」の表（チェックボックス、
各列の枚数と担当）、その下に「レイアウト」「原画」「動画」それぞれの演出・作監・演助・（無題の4つ目）、
いちばん下に MEMO。入れた値と保存された場所：

| 画面 | 入れた値 | `header.workSlip` |
|---|---|---|
| 原画のチェック | 入れる | `works[0].enable: true` |
| 原画 1 行目（A 列にあたる）枚数・担当 | 5・架空太郎 | `works[0].tracks[0]`：`numberOfSheets: 5`, `artist: "架空太郎"` |
| 原画 2 行目 | 2・架空花子 | `works[0].tracks[1]` |
| 動画のチェック | 入れる | `works[1].enable: true` |
| 動画 a 行 | 7・架空次郎 | `works[1].tracks[0]` |
| レイアウト 演出・作監・演助・4つ目 | EnA・SkB・EjC・FrD | `processes[0]`：`director`, `chief`, `assistant`, `free` |
| 原画 演出 | EnE | `processes[1].director` |
| 動画 演助 | EjF | `processes[2].assistant` |
| MEMO | test memo (fictional) | `memo` |

- `works` は2つ（原画＝ACTION 欄の列 A〜G、動画＝CELL 欄の列 a〜g）、それぞれ `tracks` が7つ
- `processes` は3つ（レイアウト・原画・動画の順）
- `freeRole`（4つ目の欄の役職名にあたるらしい）は画面で入れる場所が見当たらず、空のまま
- ダイアログの「枚数」の左にもう1列数字（3・2）があるが、これは保存されない（シートから数えた値らしい）
- 日本語は担当欄では入ったが、演出などの欄と MEMO では入力がうまくいかず（IME の都合）、英数字にした

### このクレートでの読み書き

- 4枚とも読める。`tdts_cam.tdts`・`tdts_workslip.tdts` は TDTS に書き戻すと**バイト一致**
  （欄5・作業伝票の値を含めて保てている）
- XDTS に変換すると、作業伝票とダミーコマが失われると `Sheet::losses` が言う

### まだ確かめていないこと

- 最新版 3.8.0 での同じ確認（`version`、`free` の形、`null` のキー）。この PC は v2.45.0 のまま
- version 7 と 10 の違い
