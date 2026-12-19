# 東映アニメーション デジタルタイムシート v3.8.0（Windows）の保存と書き出し

2026-12-19 に確かめた。ブックと公式の印（`id` 1）を入れたファイルをこちらで作ってアプリで開き、保存し直したもの、書き出したもの。中身はどれも架空。

| ファイル | 作り方 |
|---|---|
| `books_input.tdts` | `incoming/tdts/tdts_action_and_cell.tdts`（v2.45.0、version 10）に、remaping の形の `books`（各トラックに `frames: []`）を足したもの。アプリに渡した入力 |
| `books_saved.tdts` | `books_input.tdts` を開いて [名前を付けて Tdts ファイルを保存] |
| `empty_saved.tdts` | 新規のまま何も入れずに保存 |
| `empty_export_action.xdts` | 同じシートの [名前をつけて Xdts ファイルを書き出す(ACTION欄)] |
| `marks_input.xdts` | `CEL_MARK_1`・`CEL_MARK_2`（2026-12-01 版の仕様書の `id` 1）を持つ XDTS。アプリに渡した入力 |
| `marks_saved.tdts` | 新規のシートに [Xdts ファイルを選択して読み込む(ACTION欄)] で `marks_input.xdts` を読み込んで保存 |
| `marks_export_action.xdts` | 同じシートの [名前をつけて Xdts ファイルを書き出す(ACTION欄)] |

## 分かったこと

### version と `free`

- TDTS の保存も XDTS の書き出しも **`"version": 11`**。ブックの有無など、中身によらない（v2.45.0 はどちらも 10）
- version 10 の TDTS（`books_input.tdts`）も開ける
- `free` は**空の配列**で、`[` と字下げした `]` の2行で書かれる（v2.45.0 は空のオブジェクト）
- XDTS の書き出しは直下が `free`・`timeTables`・`version` で、`header` は無い。`timeTables[]` に `footDummykomas`・`headDummykomas`、`data[]` に `fontColorId` がある

### ブック（`books`）

- アプリは `books` を読み、欄の名前の上にブックを表示する（`BOOK1` が A と Amask の間、`BG` と `BOOK2` が Amask の右）
- 保存し直した形は次のとおりで、remaping の `frames: []` は落ちる

```json
"books": [
    {
        "fieldId": 0,
        "tracks": [
            { "texts": [ "BOOK1" ], "trackNo": 1 },
            { "texts": [ "BG", "BOOK2" ], "trackNo": 2 }
        ]
    }
],
```

- `trackNo` はその左にある ACTION 欄の列の数、`texts` はそこに重ねたブックの名前。キーはタイムテーブルの先頭（アルファベット順）
- ブックの無いシート（`empty_saved.tdts`）には `books` キーが無い
- 画面でブックを作る操作はまだ見つけていない

### 公式の印（`id` 1）

- `marks_input.xdts` を読み込んでも、丸や三角は表示されない
- `id` 1 の項目は残るが、値は5文字に切られて `CEL_M` になる（`CEL_MARK_1` と `CEL_MARK_2` の区別も消える）。保存にも書き出しにもそのまま出る
- つまり v3.8.0 は 2026-12-01 版の仕様書の印をまだ知らない
