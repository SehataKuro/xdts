# CLIP STUDIO PAINT EX 5.1.5（Windows）の XDTS 書き出し

issue #8 の「Windows で確かめること」のためのファイル。架空の内容のキャンバスから
[ファイル]→[アニメーション書き出し]→[タイムシート情報] で書き出した。

- 版：**CLIP STUDIO PAINT EX Version 5.1.5 202609151957（64 ビット）**。`tests/data/csp_5_1_5_*.xdts`
  を書いた macOS 版と**同じ版・同じビルド**
- OS：Windows 11 Pro 26200

## 作った内容

`incoming/csp/README.md`（macOS の3枚）とは別の、より小さいキャンバス。
GUI 操作が不安定だったため同じ内容は再現できておらず、形を比べるのに足りるところまでにした。

- 24fps、24 コマ、320×240
- 欄0 トラック0（アニメーションフォルダー）：0–5 = 1、6–11 = 2、12–23 = 1
- `win_5_1_5_nocamera.xdts`：上記のみ
- `win_5_1_5_camera.xdts`：2D カメラフォルダー「カメラ 1」を足し、12 コマ目から 12 コマの
  範囲トラックラベル「PAN」を付けた（カメラのキーフレームは置いていないので値は一定）

## 分かったこと

**形は macOS の 5.1.5 と完全に同じ。** `csp_v5.xdts` との違いは OS 差ではなく版差。

| | Windows 5.1.5 | macOS 5.1.5 | `csp_v5.xdts` |
|---|---|---|---|
| 1 行目 | `exchangeDigitalTimeSheet Save Data` | 同じ | 同じ |
| 直下のキー順 | timeTables, version, header | 同じ | version, header, timeTables |
| `timeTables[]` | duration, fields, name, timeTableHeaders | 同じ | name, duration, timeTableHeaders, fields |
| `fields[]` | tracks, fieldId | 同じ | fieldId, tracks |
| `frames[]` | data, frame | 同じ | frame, data |
| `timeTableHeaders[]` | names, fieldId | 同じ | fieldId, names |
| 字下げ | なし | なし | 2 |
| `:` の後の空白 | なし | なし | あり |
| 末尾の改行 | **なし** | なし | あり |
| 改行コード | **LF（0x0A）** | LF | — |
| BOM | **なし** | なし | — |
| `version` | 5（カメラありでも） | 5 | 5 |

- 欄5（カメラ）の `values` は Windows でも `[ラベル, X, Y, 拡大率, 回転, 回転中心X, 回転中心Y]`
  の7つ、小数1桁の文字列。範囲ラベルの先頭コマにラベル名、続くコマは `SYMBOL_HYPHEN`
- このクレートは2枚とも読め、書き戻すと**バイト一致**する
  （`cargo run --example convert -- <in> <out>`）

## 確かめていないこと

- Windows 版の CSP がこのクレートの書き出しを読めるか（[ファイル]→[読み込み]に辿り着けなかった）
- 中割ラベル・空セル・複数トラック・カメラのキーフレームの Windows での出力
  （形が一致している以上、差は出ないと考えられる）
