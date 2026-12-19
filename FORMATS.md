# 形式ごとの対応と検証

このクレートが各形式をどこまで扱い、それを何で確かめたかの記録です。形式の細部は [README](README.md) にあります。ここでは「何を根拠にしたか」「何を確かめたか」「何を確かめていないか」を分けて書きます。

根拠の強さは次の3段階で書き分けます。

- **実物**：その形式を定めたアプリケーション、またはそれを読み書きするアプリケーションが実際に書いた・読んだファイルと突き合わせたもの
- **第三者実装**：別の実装のソースコードや、その実装を実際に動かした結果に合わせたもの。公式の根拠ではない
- **合成**：仕様や構造から手で作ったデータ。形の確認にはなるが、アプリケーションとの互換の証拠にはならない

## 確認資料（2026-11-29）

### XDTS

- 公式仕様 [XDTS File Format 2018-11-29](https://vd.clipstudio.net/clipcontent/paint/app/ToeiAnimation/XDTSFileFormat_ja.pdf)（version 5、PDF の更新日 2018-11-27）と [2022-12-06](https://vd.clipstudio.net/clipcontent/paint/app/ToeiAnimation/XDTSFileFormat_ver10_ja.pdf)（version 5 / 10、PDF の更新日 2022-12-05。英語版は同じディレクトリの `XDTSFileFormat_ver10_en.pdf`）。2022-12-06 版のスキーマは `"version": {"enum": [5, 10]}`、`fieldId` は `[0, 3, 5]`。
- 公式仕様 **2026-12-01 版**（`XDTSFileFormat_20261201_ja.pdf` / `_en.pdf`、同じディレクトリ）。公式のダウンロードページ [celsys.com/xdts](https://www.celsys.com/xdts/) が 2026-12 から配っている。変更履歴は2項目：「指示の種類id=1用の記述を追加」「versionプロパティのenum制約を削除」。`version` は `"type": "integer"` だけになり、番号の意味は書かれていない。`data[].id` は `[0, 1]` で、`id` 1 の `values` は1要素、`CEL_MARK_1`（原画 ◯）か `CEL_MARK_2`（中割り参考 △）。`fieldId` は `[0, 3, 5]` のまま。`free`・`headDummykomas`・`footDummykomas`・`fontColorId` はスキーマに無い（2026-11-29 の時点では 2022-12-06 版が配られていて、`_ver11_*.pdf` などは 404 だった）
- CLIP STUDIO PAINT の[リリースノート](https://www.clipstudio.net/ja/dl/release_note/)
  - Ver.1.8.4（2018-11）：XDTS の入出力に対応
  - **Ver.1.13.0（2022-12-06、version 10 の仕様書と同じ日）**：XDTS の書き出しに 2D カメラ情報（「フレーム毎のXY座標、拡大率、回転角等」と範囲ラベル）を追加。1.12.11 以前で読むとカメラ情報は除かれる。同じ版で東映デジタルタイムシートに**動画欄（CELL欄）**が追加された。同じ版の修正に「開始フレームをまたいだクリップを持つトラックの開始フレームが空セルとして出力される」がある——**1.13.0 より前の CSP が書いた XDTS では、トラック先頭の × がこの不具合による可能性がある**
  - XDTS の version を変えたという記述はどの版にもない
- 東映アニメーション デジタルタイムシート for Windows [配布ページ](https://www.clipstudio.net/ja/dl/toeianimation/)（Ver.3.8.0）：カメラ情報の読み込みは Ver.2.45.0 以降。CSP からの読み込み時に小文字 `x` を空セルにする設定、中割記号を書き出さない設定がある
- CSP から外部アプリを直接呼び出す連携の技術資料は**非公開**（celsys.com/xdts の問い合わせフォーム経由）。通常の書き出しと連携時の出力の違いは公開資料からは分からない
- 公開 JSON Schema と非公式拡張 p1：[XDTS-uext](https://github.com/shun-iwasawa/XDTS-uext)
- **かつて基準にしていた `csp_v5.xdts` は外した**：CSP が書き出したシートの形だと思って置いていたが、確かめたところ**アプリケーションの書き出しではなく、XDTS を組み立てるツールの出力**だった。形式の根拠にならないので削除し、基準は下の 5.1.5 の3枚だけにした。その順と形（`version`, `header`, `timeTables`、番号が中身より先、字下げ2、`": "`、末尾改行）のファイルも読めることは、`tests/formats.rs` の `a_sheet_in_another_key_order_and_layout_is_still_read` が文書を直書きして押さえている
- **実物（CSP EX 5.1.5、macOS）**：架空のキャンバスから書き出した3枚を `tests/data/csp_5_1_5_*.xdts` にそのまま置いた（読むテストは `tests/csp_5_1_5.rs`）。分かったこと：
  - カメラの位置があっても `version` は **5**。`options`・`subversion` は無い。2022-12-06 の仕様書は `version` に 10 を許し、カメラワーク欄の要素数を「1〜7」に広げているが、**カメラ値と version 10 を結びつける規則は書いていない**（スキーマは1つで、version ごとに中身を分けていない）。CSP Ver.1.13.0 のリリースノートは「1.13.0以降で書き出したxdtsを1.12.11以前で読み込むと、範囲ラベルを含めた2Dカメラ情報が除外されます」と書いており、古い CSP でも開けるように 5 のままにしていると読める
  - キーの順と形：`timeTables`, `version`, `header` の順、欄・コマでは中身が番号より先（`tracks` → `fieldId`、`data` → `frame`、`names` → `fieldId`。`trackNo` → `frames` は同じ）、キーごとに改行・字下げなし・コロンの後に空白なし、末尾に改行なし。この順は `synthetic_v5.xdts` と同じ。**このクレートの XDTS の書き出しはこの 5.1.5 の形に合わせ、3枚とも書き戻すとバイト一致する**
- **実物（CSP EX 5.1.5、Windows）**：同じ版・同じビルド（202609151957）の Windows 版から書き出した2枚を `incoming/csp/win/` に置いた。**キーの順・字下げ・`:` の後の空白・末尾の改行の無さ・改行コード（LF）・BOM の無さ・`version` 5 まで macOS と完全に同じ**。つまり書き出しの形は OS では変わらない。版ごとに書き分ける機能は要らない（issue #8）
  - 欄5（カメラ）の `values` は `[ラベル, X, Y, 拡大率, 回転, 回転中心X, 回転中心Y]`、数値は小数1桁の文字列。範囲ラベルの先頭コマにラベル名、続くコマは `SYMBOL_HYPHEN`
  - 欄5は**範囲ラベルのあるコマにしか出ない**。そのコマすべてに、キーの間を補間した値が入る（等間隔ではなく両端が緩やか）。ラベルの外のキーフレームはファイルに残らない
  - カメラフォルダーを非表示にすると、欄5は `fields` からも `timeTableHeaders` からも消える
  - 中割ラベルはセル番号の代わりに ○ = `SYMBOL_TICK_1`、● = `SYMBOL_TICK_2`。同じセルの指定し直しは同じ番号の変化点として出る。レイヤー名「フォルダー1」は `"フォルダー 1"` と空白入りで出る
  - 台詞：この版には台詞の機能が見当たらず、欄3は書き出せない
- **読み戻し（CSP EX 5.1.5、macOS、2026-12-01）**：上の書き出しの `version` を 10 に変えただけのファイルと元の version 5 のファイルを読み込ませて比べた（`incoming/csp/readback/`、結果は `RESULTS.md`）
  - version 10 もエラーや警告なしに読み込み、セル・トラックラベル・カメラ欄の出るコマは version 5 と同じになる。読み込んだものを書き出し直すと、version 10 から読んでも 5 から読んでもバイト単位で同じファイルになり、`version` は 5
  - **CSP は XDTS のカメラ値（位置・拡大率・回転）を読み込みに使わない**（version によらない）。2D カメラフォルダーとトラックラベル（`FIX`・`PAN` と範囲）はできるが、位置などは新規カメラの初期値になり、書き出し直すと全コマが初期値になる。CSP にとって XDTS のカメラ値は書き出すだけのもの（リリースノートでは、東映デジタルタイムシートで確認・編集し After Effects に渡すためのもの）
  - したがってこのクレートが version 10 を書いても CSP 5.1.5 で困ることは無いが、10 にして得るものも無い。書き出しは CSP と同じ 5 のままにする
- OpenToonz の XDTS 入出力：`toonz/sources/toonz/xdtsio.cpp`（下の TNZ と同じコミット）。書き出しは常に version 5（`Ver_2018_11_29`）。欄3・欄5は enum に定義があるだけで読み書きしない。p1 はコミット `2ab05f88`（2024-12-23）から
- **version 11**：**東映デジタルタイムシート v3.8.0 が書く**（下の「実物（東映 DTS v3.8.0、Windows）」）。TDTS の保存も XDTS の書き出しも 11。DiTiS の初期版も 11 を書いていた——初回コミット `295b38e`（2026-02-22）の `js/parsers.js` の `generateXdtsData` と `generateTdtsData` が `version: 11` を固定で書き、コミット `cef38d4`（2026-10-12）で 5 / 10 に直された。DiTiS 初期版の null のキー（`comas`・`komas`・`tableHeader`・`tableHeaders`・`timeLineHeaders`・`timeTableData`）は東映 DTS v2.45.0 が CELL 欄から書き出した XDTS（`incoming/tdts/tdts_export_cell.xdts`）とまったく同じで、`"free": []` は v3.8.0 の書き出しと同じ。DiTiS は東映 DTS の新しい版を手本にしていたと読める。2026-12-01 版の仕様書は `version` の enum を削除したので、11 は仕様違反ではないが、意味の定義も無い。このクレートはどの version も書かれたとおりに読む

### TDTS

- 公開仕様・公開スキーマは**見つかっていない**
- **実物**：東映アニメーション デジタルタイムシートが保存したシート1枚（version 10）。リポジトリには入れず、同じ形で中身を架空にした `tests/data/saved_v10.tdts` を基準にしている
- 動画欄（CELL欄）の存在：上の CSP Ver.1.13.0 のリリースノート（公式）
- **第三者実装**：DiTiS の [FORMATS.md](https://github.com/MisakiAkatsuki/ditis/blob/main/FORMATS.md) が参照する [remaping の lib_TDTS.js](https://github.com/kiyo-nekomataya/remaping/blob/master/www/nas/lib/lib_TDTS.js)。CELL 欄が欄4であることはこれによる（実物でも確かめた。下記）。以前はリビジョン履歴の読み方もこれによっていたが、実物と合わなかった（下記）。公式仕様ではない。DiTiS の FORMATS.md が TDTS の version に挙げる 11 は、東映 DTS v3.8.0 も書く（下記）
- **ブック（`books`）**：remaping の `lib_TDTS.js` が `TimeTable.books` として持つ。v3.8.0 の実物で確かめた（下記）
- **実物（東映 DTS v2.45.0、Windows）**：架空のシートを保存・書き出したものを `incoming/tdts/` に置いた（issue #14）。分かったこと：
  - `timeTableHeaders` には欄0〜5 が常に並ぶ。0 = ACTION（`A`, `Amask`）、1・2 = 画面に無し（名前は空）、3 = SOUND（`S1`, `S2`）、**4 = CELL（動画欄、`a`〜`g`）**、5 = CAM（`1`, `2`）。**欄4 が CELL であることを実物で確かめた**。ACTION と CELL の両方に値があるシートは欄0 と欄4 の2つの `fields` 要素になる
  - **XDTS に書き出すと、ACTION 欄・CELL 欄のどちらを書き出しても中身は `fieldId` 0 になる**。`timeTableHeaders` には欄0・3・5 が残り、CAM の列名は `CAM1`, `CAM2` に変わる
  - **TDTS の保存も XDTS の書き出しも `version` は 10**。10 は実際に使われている番号で、CSP が 5 を書いているのは古い CSP との互換のためという読みが強まる（ただし今回はカメラの値を入れたシートは作れていない）
  - 整形は字下げ4・`": "`・末尾に改行あり・LF・BOM 無し。CSP の XDTS とは別物
  - CSP に無いキー：直下の `free`、`timeTables[]` の `footDummykomas`・`headDummykomas`、`data[]` の `fontColorId`
  - `workSlip` は `{ memo, processes[3]{assistant, chief, director, free, freeRole}, works[]{enable, tracks[]{artist, numberOfSheets}} }`。担当者は `artist`、枚数は `numberOfSheets`（値を入れた実物はまだ無い）
  - **同じファイルに上書き保存しても `timeTables` は増えない**
  - **兼用カットとタブ**（issue #22、`incoming/tdts/kenyou/`）：[タイムシート]→[兼用カット追加] で増えるのは **`timeSheets[]`**（兼用カット1つが `timeSheet` 1つ）。1つの `timeSheet` の **`timeTables` はシートのタブ**（`sheet1`, `sheet2`, … とタブの `+` で足す。「シート追加」で別のタブの中身を写して始められる）。どのタブも同等に編集でき、**XDTS へは表示中のタブ1枚だけ**が書き出される。リビジョン（保存の履歴）ではない。**兼用カットはカットごとに自分のヘッダ（カット番号・シーン・話数）を持つ**。中身の無いシートには `fields` キーが無い。XDTS の書き出しには `header` が無い。このクレートは1カットを1つの `Sheet` とし（`tdts::cuts_from_str` / `cuts_to_string`）、タブはすべて `Sheet::tables` に読む。基準ファイルは `tests/data/tabs_v10.tdts`（3カット、3つ目にタブ3つ）と `tests/data/cuts_v10.tdts`（カット 12 と兼用カット 13）
  - このクレートは3枚とも読め、TDTS は書き戻すと**バイト一致**する
- **実物（東映 DTS v3.8.0、Windows）**：2026-12-19 に確かめた。ファイルは `incoming/tdts/v3.8.0/`（中身は架空）。分かったこと：
  - **TDTS の保存も XDTS の書き出しも `version` は 11**。シートの中身（ブックの有無など）によらない。v2.45.0 は 10 だった。version 10 の TDTS も開ける
  - **`free` は空の配列 `[]`**（v2.45.0 は空のオブジェクト `{}`）。TDTS の `timeSheets[]` でも、XDTS の直下でも。書き方は `[` と、字下げした `]` の2行
  - XDTS の書き出しは直下に `free`・`timeTables`・`version`（`header` は無い）、`timeTables[]` に `footDummykomas`・`headDummykomas`、`data[]` に `fontColorId` を持つ。どれも公式スキーマに無い
  - **ブック**：ACTION 欄の列の間に置くブックは、タイムテーブル直下の `books: [{fieldId: 0, tracks: [{texts, trackNo}]}]`。`trackNo` はその左の ACTION 欄の列の数（置き場所）、`texts` はそこに重ねたブックの名前。remaping の形（各トラックに `frames: []`）で入れたファイルを開くと、欄の名前の上にブックが表示され、保存し直すと `frames` が落ちて `texts` と `trackNo` だけになる。ブックの無いシートには `books` キーが無い。基準ファイルは `tests/data/books_v11.tdts`
  - **公式の印（`id` 1）をまだ知らない**：`CEL_MARK_1`・`CEL_MARK_2` を持つ XDTS を読み込むと、丸も三角も付かず、`id` 1 の値は5文字に切られて `CEL_M` になる（セル番号の欄の長さと同じ）。TDTS の保存にも XDTS の書き出しにも、その `CEL_M` がそのまま出る（`marks_saved.tdts`、`marks_export_action.xdts`）
  - このクレートは TDTS 2枚（`books_saved.tdts`、`empty_saved.tdts`）を読んで書き戻すと**バイト一致**する

### STS（シラヘイタイムシート）

- 元のアプリケーション（ShiratakeSoftware）は配布サイトが閉鎖されている（[Internet Archive](https://web.archive.org/web/20150920054052/http://striping2nd.or.tv/sts/)）。仕様書は無い
- **第三者実装**：[remaping](https://github.com/kiyo-nekomataya/remaping) の `www/nas/lib/lib_STS.js`（コミット 3633796、2025-08-22）。元のアプリが保存したファイルを読むための実装
- **第三者実装（実行）**：[DiTiS](https://github.com/MisakiAkatsuki/ditis) の `js/parsers.js` の `generateStsBuffer` / `parseStsFile`（コミット 0405796、v2026.10.13.2）。いま `.sts` を書いている実装で、`tools/check-ditis.mjs` が実際に動かす
- **別の書き手のファイル**：[AE_RemapTria](https://github.com/bryful/AE_RemapTria) のサンプル（コミット 20189a9、MIT）。Shift_JIS の列名と4桁の番号を持つ。元のアプリと AE_RemapTria のどちらが書いたかは記録が無い。`tests/data/remaptria_sjis.sts`

### DiTiS 独自形式（.ditis / .json）

- 公開仕様は無い。形式を定めているのは DiTiS 自身のコード
- **実物（実行）**：DiTiS の `js/fileOperations.js` の `buildDitisJson` / `normalizeSheetForSave` / `loadSheetData` と、`js/parsers.js` の `buildTimesheetTable` / `generateXdtsData` / `importExchangeTimesheet`（コミット 0405796）。`tools/check-ditis.mjs` がこれらを Node で動かし、`tests/data/ditis_*.ditis` はこのとき DiTiS のコードが書いたファイル

### TNZ（OpenToonz / Tahoma2D のシーン）

- 公開仕様は無い。形式を定めているのは OpenToonz のコード（[opentoonz](https://github.com/opentoonz/opentoonz) コミット 7ccd773e、2026-11-26。前回照合した a250456 から `xdtsio.cpp` と列・セルの保存コードに変更は無い）
  - 書き方：`toonz/sources/common/tstream/tstream.cpp`（`TOStream`）
  - 列・セル・レベル：`toonzlib/txshlevelcolumn.cpp`、`txshmeshcolumn.cpp`、`txshsoundcolumn.cpp`、`txsheet.cpp`、`txshsimplelevel.cpp`、`txshchildlevel.cpp`、`tstageobjecttree.cpp`、各列の `PERSIST_IDENTIFIER`
  - 解釈：`toonz/sources/toonz/xdtsio.cpp`（OpenToonz 自身の XDTS 書き出し）。列は `getFirstFreeColumnIndex`（何かを持つ最後の列）まで。サウンド列は `TXshCellColumn` の派生で、空のラベルの列になる（`XdtsTimeTableFieldItem::build`）
  - FPS は `<properties><outputs><output name="main"><fps>`、出力範囲は同じ場所の `<range>`（`sceneproperties.cpp`）。カメラは `<pegbar id="Camera1">` の `TDoubleParam`（`tstageobject.cpp`）
- [Tahoma2D](https://github.com/tahoma2d/tahoma2d)（コミット 0ca33cb8、2026-10-17）：`xdtsio.cpp` は OpenToonz の 2024-02-02 の状態で p1 を持たない。セルマークの既定が違う（○ 0、● 1）。暗黙のホールド（環境設定 `EnableImplicitHold`、シーンには保存されない）、ストップフレーム（セル `x`、`TFrameId::STOP_FRAME`）、ループ（`<loops>`）、フォルダ列・ペグバー列を持つ
- **実物**：OpenToonz の公式サンプルシーン [opentoonz_sample](https://github.com/opentoonz/opentoonz_sample)（コミット ff0c39d、OpenToonz 1.2.0 で保存）の `dwanko_run.tnz`、`cleanup.tnz`、`tga_paint.tnz`。ライセンスが CC BY-NC 4.0 なので**リポジトリには入れていない**

## 読み込み・保存

| 形式 | 読み込み | 保存 | 書き出しの基準 |
|---|---|---|---|
| XDTS | version 5 / 10。知らない version（11 など）も拒否せず、書かれたとおりに読む | 5（カメラ位置があっても。CSP EX 5.1.5 と同じ）。p1 の印があれば `subversion: "p1"` | `csp_5_1_5_*.xdts`（CSP EX 5.1.5 の書き出しとバイト一致） |
| TDTS | version 5（直下の `timeTables`）、7 以降（`timeSheets`） | 読んだ version（7 以上）。それ以外は 10 | `saved_v10.tdts`（実物とバイト一致） |
| STS | 列数1バイト、コマ数・セルは u16。列名は UTF-8、それ以外は Shift_JIS（CP932） | u16・UTF-8。DiTiS が書くファイルとバイト一致 | DiTiS の `generateStsBuffer` |
| DiTiS | `version` / `sheets`。古い `{id, name}` と `data` を ID で引く形も | 新規シートは DiTiS と同じキー・順序・インデント2 | DiTiS の `buildDitisJson` |
| TNZ | トップ Xsheet のセル列（セルマークの印を含む）と台詞列 | **しない** | OpenToonz の `xdtsio.cpp` の解釈（1枚絵の番号だけ意図して `1`） |

### 共通の規則

- シートは**変化点の列**として持つ。コマとトラック番号は0始まり。値は次の変化点まで続く
- セルの値は**書かれた文字列のまま**持つ。`a0001`、`001`、`BG12` を数値に直さない（例外は TNZ のフレーム番号の桁埋め、STS の数値で、どちらもその形式の書き方による）
- 記号は `SYMBOL_NULL_CELL`（×）、`SYMBOL_TICK_1`（○）、`SYMBOL_TICK_2`（●）、`SYMBOL_HYPHEN`（前の指示の継続）
- **書けないものは別の値に置き換えない**。置き場所のない値は、その形式に書かない（XDTS の `episode`・`direction`、DiTiS の台詞・カメラ欄、STS の記号など）か、`Error::Unsupported` で断る（STS の `a0001` など）。どちらになるかは書く前に `Sheet::losses` で分かる
- 知らないキーと読まない欄は捨てずに保ち、**読んだ形式にだけ**書き戻す（`Sheet::read_from`、`Extra`、`TimeTable::extra_fields`）。対象は XDTS・TDTS・DiTiS。DiTiS のシートでは、バイト単位で戻すためにモデルが持つキーも含めた全キーを順に保つ
- 公開仕様に FPS は無い。FPS を持つのは DiTiS と TNZ で、`TimeTable::fps` に読む。XDTS・TDTS・STS のシートは `None`（24fps として読まれる。DiTiS は 24 以外のシートを XDTS・TDTS に保存しない、`js/parsers.js` の `buildTimesheetTable`）
- 形式の判別は**中身の先頭**で行い、拡張子は見ない（`from_bytes` / `from_str`）
- 長さとコマ番号は `MAX_FRAMES`（100万）まで、DiTiS の書き出しは `ditis::MAX_CELLS`（1,000万値）まで。どちらもこのクレートの上限で、形式の上限ではない

## 検証と限界

### 実行するもの

| コマンド | 何を確かめるか |
|---|---|
| `cargo test` | `tests/formats.rs`（XDTS・TDTS：往復、実物とのバイト一致、キー構成、カットとタブ、p1、知らないキー・欄、version 11、v3.8.0 のブック）、`tests/p1.rs`（印と絵の番号の組、公式の印と p1 の両方）、`tests/losses.rs`（変換で失われるものの一覧と、それが書き出しの失敗と一致すること）、`tests/robustness.rs`（壊れた・巨大な・深いファイル）、`tests/sts_tnz.rs`（STS：DiTiS 形・remaping 形・AE_RemapTria のファイル、書けない値の拒否。TNZ：OpenToonz の書き出しと同じ解釈）、`tests/ditis.rs`（DiTiS が書いたファイルの往復・読み込み）、各モジュール内のテスト、README のコード例 |
| `cargo test --test json_oracle` | 同梱の JSON 読み書きを `serde_json`（テスト時だけの依存）と数千の文書で突き合わせる |
| `node tools/check-ditis.mjs /path/to/ditis` | DiTiS のチェックアウトから関数を取り出して Node で動かし、STS と DiTiS 独自形式をこのクレート（`cargo run --example convert`）と突き合わせる。8項目。下を参照 |
| CI（`.github/workflows/ci.yml`） | fmt・clippy・doc を警告なしで、`cargo test` を Linux と Windows で（fixture の改行がバイト単位で届くか）、`rust-version`（1.85）でのビルド |

`tools/check-ditis.mjs` の8項目は次のとおりです。DiTiS の関数は書き換えずに使い、アプリ側の表示や通知の関数だけを空にしています（`parseStsFile` は読んだシートをアプリに追加する最後の行だけ、返す形に変えています）。

1. DiTiS が書いた STS を、このクレートが読んで書き戻すとバイト単位で同じ
2. このクレートが書いた STS を DiTiS が読むと、DiTiS が書いたときのセルになる
3. DiTiS で作った新規シートの `.ditis` が、バイト単位で同じに戻る
4. その `.ditis` からこのクレートが書いた XDTS を DiTiS が取り込むと、同じセルになる
5. このクレートが `.ditis` から読む変化点が、DiTiS 自身の XDTS 書き出しの指示と同じ。往復だけでは、`○` を記号に直さず文字列のまま通す誤りが見つからない（その誤りを入れると 1〜4 は通り、5 だけが落ちることを確認した）
6. DiTiS が XDTS から取り込んだシートの `.ditis`（`timesheetSource` を持つ）が、バイト単位で同じに戻る
7. このクレートが XDTS から書いた `.ditis` を DiTiS が開くと、DiTiS が同じ XDTS を取り込んだときと同じセルになる
8. このクレートが TNZ から書いた `.ditis` を DiTiS が開ける

TNZ は `cargo run --example convert -- scene.tnz out.xdts` で手元のシーンを確かめられます。公式サンプル3本は、列の数・列名・各列の変化点が `xdtsio.cpp` の解釈どおりになることを確認しました（`dwanko_run.tnz` はエフェクト列が空の列として残ることも含めて）。サウンド列の扱いを直した後も、3本の読み出しは変わっていません（3本ともサウンド列を持たないため、その修正の裏付けにはなりません）。

### 形式ごとの確かさ

| 形式 | 実物 | 第三者実装 | 合成 |
|---|---|---|---|
| XDTS | CSP EX 5.1.5 の書き出し3枚（カメラ・中割・空セル入り）とバイト一致。それより前の CSP の書き出し（v5、版不明）の形も読む | OpenToonz の `xdtsio.cpp`（p1） | `synthetic_v5.xdts`（読み込みのみ） |
| TDTS | 東映 DTS の保存シート（v10）とバイト一致 | remaping / DiTiS（欄4） | `synthetic_v7.tdts`（読み込みのみ）、手で組んだ欄4と両方のセル欄 |
| STS | AE_RemapTria のサンプル（書き手は不明） | DiTiS を実行（バイト一致）、remaping を読解 | remaping 形（u16・Shift_JIS）のファイル |
| DiTiS | DiTiS のコードを実行（新規シート・取り込んだシートともバイト一致） | — | 古い `{id, name}` 形のファイル |
| TNZ | 公式サンプル3本（OpenToonz 1.2.0、リポジトリ外） | OpenToonz のソースを読解 | `synthetic.tnz` |

公開されているリポジトリでも実物のサンプルを探しました（2026-11-29）。CSP が書いたと見られる version 5 の XDTS（[Ptheusr/Leveling](https://github.com/Ptheusr/Leveling) の `slime cỏ.xdts`、AGPL-3.0 のため取り込まず）と、OpenToonz 系の出力と見られる最小の XDTS（[opentoonz/ppm](https://github.com/opentoonz/ppm) の `c0001_LO_ts.xdts`）はこのクレートで読めて、XDTS で往復することを確認しました（リポジトリには入れていません）。**version 10・11、p1、台詞欄・カメラ欄、TDTS の複数シート・欄4・作業伝票を持つ実物は見つかりませんでした（のちに東映 DTS で自分で作った。`incoming/tdts/`）。**

### 限界

- **TDTS**：仕様書が無く、基準は実物の形を写したもの（`saved_v10.tdts`、欄0にセル）と、東映 DTS v2.45.0 で兼用カットとタブを足して保存したもの（`tabs_v10.tdts`・`cuts_v10.tdts`）です。欄4の扱いは実物の形と手で組んだファイルに基づきます。兼用カットのあるファイルはカットごとの `Sheet` として読み書きし、カットごとのヘッダを保ちます（`cuts_v10.tdts`）。読む欄の中のフレームや `data` にある知らないキーは保ちません
- **XDTS**：実物との照合は CLIP STUDIO PAINT EX 5.1.5 の書き出し（version 5、カメラワーク欄あり）です。アプリケーションが書いた version 10 のファイルは `tests/data/` にありません（5.1.5 はカメラ位置があっても 5 と書きます）
- **STS**：元のアプリケーションも、それが書いたと確かなファイルも手元に無く、元のアプリとの互換は remaping の実装を読んだことだけが根拠です。Shift_JIS は CP932 として読み、変換表は Python の `cp932` コーデックから生成したものです（`python3 tools/gen-cp932.py` で再生成して一致を確かめられます）。書き出す列名は UTF-8 なので、日本語の列名は元のアプリでは化けるはずです。256 コマ以上のシートは DiTiS では開けません
- **DiTiS**：動かしたのは DiTiS の関数で、アプリそのもの（Tauri の画面やファイル I/O）ではありません。バイト単位の往復は、DiTiS の新規シートと XDTS から取り込んだシートの2つの形で確かめています。セルを変えた後の `data` はモデルから書き直すので、空のコマの `×` と `""` の区別はそこで失われます（DiTiS にとっては同じ）。台詞・カメラ欄と p1 の印は書きません
- **TNZ**：OpenToonz を動かして書き出した XDTS との突き合わせはしていません。根拠はソースの読解と、OpenToonz 1.2.0 で保存されたサンプル3本です。Tahoma2D に固有の保存内容（暗黙のホールド、ストップフレーム、ループ）は解釈しません。セルマークは書き出しダイアログの既定の対応（`CellMarks::default()`）で読みますが、シートごとにマーク一覧を変えている場合は呼び出し側が対応を指定する必要があります。台詞列の並べ方は架空のサンプル1つに倣ったもので、CLIP STUDIO PAINT などで台詞として表示されるかは確かめていません。サブ Xsheet の中身とカメラは読みません。書き出しはしません
- **テストデータ**：`tests/data/` の基準ファイルは、実物の形を写して中身を架空にしたものか、アプリケーションのコードに書かせたものか、ライセンスが取り込みを許す公開サンプルです。制作シートそのものは入れていません。それぞれの出どころは NOTICE にあります

## 他のアプリケーションの対応（2026-11-29）

「公開」はその製品の公式ドキュメント・リリースノート・ソースコードに書かれていること、「検証」はこのクレートで実際のファイルを確かめたこと、「—」は資料が見つからないことです。セルシスの公式ページが挙げる対応アプリは CLIP STUDIO PAINT、東映アニメーション デジタルタイムシート、XDTS Viewer（1.3以降）の3つです。

| アプリケーション | 読込 | 書出 | version | 台詞欄 | カメラ欄 | p1 | 中割記号 | 根拠 |
|---|---|---|---|---|---|---|---|---|
| CLIP STUDIO PAINT EX | ○（1.8.4〜） | ○（1.8.4〜） | 5、カメラ情報があれば 10（1.13.0〜） | — | ○（1.13.0〜、範囲ラベルも） | — | — | 公開（リリースノート）。v5 の書き出しは検証 |
| 東映 デジタルタイムシート（Windows） | ○ | ○ | — | SOUND 欄（最大8列） | CAMERA 欄（最大8列、カメラ情報は 2.45.0〜） | — | 書き出さない設定あり | 公開（配布ページ）。TDTS の保存は検証 |
| OpenToonz | ○ | ○ | 5 のみ | ×（読み書きしない） | ×（同左） | ○（2024-12〜） | ○● を読み書き、HYPHEN は読み込みのみ | 公開（ソース） |
| Tahoma2D | ○ | ○ | 5 のみ | × | × | ×（2024-02 の取り込みまで） | ○● を読み書き（マークの既定が違う） | 公開（ソース） |
| TVPaint Animation | ○（12.1.0〜） | ○（12.1.0〜。Action 列か Cell 列を選ぶ） | — | —（Dialogue 列はあるが XDTS への出力の記述は無い） | カメラの Movement Type キーを出力 | — | Roles（未完・完了の中割、Breakdown）の区別を持つ。XDTS でどう書くかは不明 | 公開（[ドキュメント](https://doc.tvpaint.com/docs/timesheet/timesheet-import-export)）。Loop・Ping-Pong は普通のコマとして、カメラレイヤーの Pre/Post-Behavior は保存されない |
| DiTiS | ○ | ○ | 5 / 10（初期版は 11） | — | — | × | ○● | 公開（ソース）。実行して検証 |
| AE: TimeSheetReader | ○ | × | — | 欄3を表示 | 欄5を表示 | — | ○● で原画トラックを判定 | 公開（ソース） |
| AE: xsImport | ○ | × | — | ×（欄0のみ） | × | — | — | 公開（ソース） |
| Krita: KritaToXDTS | × | ○ | — | ×（欄0のみ） | × | — | — | 公開（ソース） |

TVPaint のファイルの実物は見つかっていません。XDTS への出力でどの記号・どのキーを使うかは、実物で確かめる必要があります（下のチェックリスト）。

## 手動検証のチェックリスト

このクレートからは動かせないアプリケーションでの確認です。作ったファイルは中身を架空にしたうえで渡してもらえれば、形を写した基準ファイルにします（制作シートそのものは入れません）。

1. **（済み：5.1.5 で確認。上の「実物（CSP EX 5.1.5）」）CLIP STUDIO PAINT EX（1.13.0 以降）で version 10**：2D カメラフォルダーに位置・拡大率・回転のキーを2つ以上と範囲ラベルを付け、セルのトラックを2本（途中に空セル、中割ラベル付きのコマ）作って「タイムシート情報」を書き出す。確かめること：`version`、カメラワーク欄の `values` の並びと単位、範囲ラベルの書き方、中割ラベルが何になるか、キーの順序
2. **（5.1.5 には台詞の機能が無く、確かめられない）CLIP STUDIO PAINT EX で台詞**：台詞を入れたシートを書き出し、欄3が出るか、どの形か
3. **東映デジタルタイムシート**
   - **済み（v2.45.0、Windows。結果は上の「実物（東映 DTS v2.45.0、Windows）」と `incoming/tdts/`）**：CELL 欄が欄4であることと、ACTION 欄と両方にセルがあるときの保存の形。TDTS の保存と XDTS の書き出しの `version`（どちらも 10）。カメラの値を入れたシートの XDTS 書き出し。作業伝票に担当者・枚数・メモを入れた保存。兼用カット（`timeSheets[]`）とタブ（`timeTables[]`）。上書き保存では `timeTables` が増えないこと
   - **済み（v3.8.0、Windows。結果は上の「実物（東映 DTS v3.8.0、Windows）」と `incoming/tdts/v3.8.0/`）**：TDTS の保存と XDTS の書き出しの `version`（どちらも 11）、`free` の形（空の配列）、ブック（`books`）の形、公式の印（`id` 1）の扱い
   - **残り**：v3.8.0 の画面でのブックの作り方（今回は `books` を入れたファイルを開いて確かめた）。v3.8.0 で原画・中割参考の印を付ける操作があるか。version 7 と 10 の違い
4. **OpenToonz**（issue #16）：サウンド列を2つのセル列の間に置いたシーンを保存し、XDTS に書き出す（両方のファイル）。サウンド列が空の列になることの実物での確認。原画・中割参考のセルマークを付けた列も入れて p1 の出力を確認。公式の印（`id` 1）を持つ XDTS を読み込めるか
5. **Tahoma2D**（issue #7）：暗黙のホールドを有効にしてストップフレームを入れたシーンと、その XDTS 書き出し
6. **TVPaint Animation（12.1 以降）**（issue #15）：2〜3レイヤー・24コマ程度、途中に空の画像（X）、Roles（原画、未完の中割、完了した中割、Breakdown）、カメラレイヤーに位置・ズーム・回転のキーと Movement Type のキー、Dialogue 列に台詞1つ。同じ内容を Action 列と Cell 列でそれぞれ書き出す（2ファイル）

## 今後の開発項目

- 上のチェックリストで得たファイルからの基準ファイルとテスト（TVPaint など。CSP のカメラワーク欄は `tests/csp_5_1_5.rs` で済み）
- Tahoma2D の暗黙のホールド・ストップフレーム・ループの解釈（実物のシーンを得てから）
- **CLI**：`examples/convert` は変換と失われるものの表示まで。形式の判別・内容の表示・比較・JSON での出力を持つ CLI を作るなら、コアの依存ゼロを保つため別クレートにする
- **他の言語から**：Python（PyO3 / maturin）、ブラウザ（wasm-bindgen）はどちらも別クレートにすれば依存ゼロを崩さずに作れる。入出力は「バイト列 → シート（JSON で表現）」「シート → バイト列」「シート → 失われるものの一覧」の3つで足りる。必要になった時点で作る
- **他の形式**：remaping の XPS は remaping 自身の実装と実物のサンプル（remaping の `www/nas/lib/test/*.xps`、版 0.5a と 0.9y）があり、次の候補。CSV はソフトウェアごとに方言が違い（CSP のタイムシート CSV、TVPaint など）、実物ごとに確かめる必要がある
