# 変更履歴

## 未リリース

XDTS の 2026-12-01 版の仕様書と、東映デジタルタイムシート v3.8.0 の実物に合わせた版です。

### 追加

- **公式の印（2026-12-01 版の仕様書）**：セルの `data[]` の `id` 1 に置く `CEL_MARK_1`（原画 ◯）と `CEL_MARK_2`（中割り参考 △）を読み、それぞれ `OPTION_KEYFRAME`・`OPTION_REFERENCEFRAME` として `Cell::options` に入れます。XDTS には p1 の `options` と並べて公式の形でも書くので、どちらか一方しか読まないリーダーにも印が届きます。定数 `CEL_MARK_1`・`CEL_MARK_2`・`xdts::ID_INSTRUCTION`・`xdts::ID_CEL_MARK` を追加しました。それ以外の値の `id` 1 は印として読みません。TDTS には今までどおり書きません（東映デジタルタイムシート v3.8.0 は公式の印を知らず、値を `CEL_M` に切ってしまうため）
- テスト：東映デジタルタイムシート v3.8.0 が保存した TDTS 2枚（`tests/data/books_v11.tdts`、`empty_v11.tdts`）。読んで書き戻すとバイト一致する
- `incoming/tdts/v3.8.0/`：v3.8.0 での確認に使ったファイル一式と、分かったことのまとめ

### 直した不具合

- TDTS の空の配列を `[]` と1行で書いていました。東映デジタルタイムシート v3.8.0 は `free` を空の配列として `[` と `]` の2行で書くので、v3.8.0 が保存したファイルがバイト一致しませんでした。空のオブジェクトと同じく2行で書きます（XDTS と DiTiS の書き方は変わりません）

### ドキュメント

- XDTS の version：2026-12-01 版の仕様書は `version` の enum 制約を削除しました。東映デジタルタイムシート v3.8.0 は TDTS の保存・XDTS の書き出しとも version 11 を書きます。「11 は DiTiS 初期版だけの番号」「公式の version は 5 と 10 だけ」としていた記述を直しました（issue #14）
- TDTS の `books`：「保存されたシートに無い」としていたのを、v3.8.0 で確かめた形（`[{fieldId: 0, tracks: [{texts, trackNo}]}]`、ブックの無いシートにはキーが無い）に直しました

## 0.3.0

制作データが失われる不具合と、外から来たファイルでプロセスが落ちる不具合を直し、変換で失われるものを書く前に知らせる仕組みを加えた版です。TDTS の兼用カットとタブは、東映デジタルタイムシートで確かめた形どおりに読み書きします。

### 直した不具合

- **TDTS の ACTION 欄が消える**：セル欄が2つとも使われている TDTS は欄4（CELL 欄）から読み、欄0（ACTION 欄）を捨てていたので、TDTS で保存し直すと ACTION 欄が空になっていました。モデルに無い欄（欄1・2など）とそのヘッダも同じく消えていました。今は `TimeTable::extra_fields` / `extra_headers` に丸ごと保ち、読んだ形式に書き戻します
- **OpenToonz のシーンの列がずれる**：サウンド列を詰めていたため、サウンド列より後ろの列が1つずつ左にずれていました。OpenToonz の書き出しと同じく、サウンド列も空の列として1列を占めます。列は「名前のある最後の列」ではなく「何かを持つ最後の列」まで（OpenToonz の `getFirstFreeColumnIndex` と同じ）になり、末尾の台詞列なども残ります
- **数百バイトのファイルでプロセスが落ちる**：40億コマを名乗る XDTS を DiTiS に書くとメモリ確保に失敗して abort していました。セルの並びや台詞の範囲が巨大なシーン、フレーム番号がオーバーフローするシーン、タグの入れ子が深いシーン（スタックオーバーフロー）も同様でした。どれもエラーを返します
- XDTS の読み込みが欄4をセル欄として読んでいました。欄4は TDTS の欄で、XDTS では知らない欄として保ちます
- **TDTS のタブが「リビジョン」として隠れる**：1つの `timeSheet` に複数ある `timeTables` を、最後を現在のシート、それより前を過去のリビジョンとして読んでいたため、最後以外のタブはシートとして見えず、XDTS に変換すると落ちていました。東映デジタルタイムシート v2.45.0 で確かめると、これはリビジョンではなく**タブ**（`sheet1`, `sheet2`, …）で、どれも同等のシートです。今はすべて `Sheet::tables` に読みます（issue #22）
- **兼用カットのヘッダが上書きされる**：兼用カットのある TDTS は、最初のカットのヘッダ（カット番号・シーン・話数・作業伝票）をすべてのカットに書いていました。兼用カットはそれぞれ自分のヘッダを持ちます。今はカットごとに `Sheet` を1つとして読み書きします
- 中身の無いシートを TDTS に書くと、アプリケーションが書かない `fields` を足していました

### 追加

- `Sheet::losses(Format)`：書く前に、そのシートが持っていて書き先に置き場所のないものを `Loss`（種類 `LossKind`・場所・書き出しが断られるか）の一覧で返します。どの形式でも、断られるものを含む一覧と書き出しの失敗が一致することをテストしています
- `examples/convert` が失われるものを表示し、`--strict` で1つでも失われる出力を書かなくなりました。兼用カットのある TDTS を TDTS 以外に書くときは、カットごとに番号付きのファイル（`out_1.xdts` など）を書きます
- 兼用カットを読み書きする `xdts::cuts_from_bytes` / `cuts_from_str`（形式を問わずすべてのカットを `Vec<Sheet>` で返す）、`tdts::cuts_from_str` / `cuts_to_string` / `cuts_to_value`、`Error::Cuts`、`Sheet::cut_extra`
- `TimeTable::fps`：OpenToonz のシーンの出力設定と DiTiS のシートから FPS を読み、DiTiS に書きます。30fps のシーンを DiTiS に書くと 24 になっていたのが直ります。24 以外の FPS を XDTS・TDTS・STS に書くと `Sheet::losses` が `LossKind::Fps` を挙げます（DiTiS の `fps` は `LossKind::Keys` に入らなくなりました）
- `MAX_FRAMES`（100万コマ）と `ditis::MAX_CELLS`（1,000万値）
- `Format::Sts`（`Sheet::losses` で書き先に指定するため。`read_from` にはなりません）
- テスト：東映デジタルタイムシート v2.45.0 が保存した、兼用カットとタブを持つ TDTS（`tests/data/tabs_v10.tdts`）と、兼用カットごとにカット番号を持つ TDTS（`tests/data/cuts_v10.tdts`）。読んで書き戻すとバイト一致する
- テスト：CLIP STUDIO PAINT EX 5.1.5 が書き出した XDTS 3枚（`tests/data/csp_5_1_5_*.xdts`）と `tests/csp_5_1_5.rs`。カメラワーク欄・中割記号・途中の空セル・同じセルの指定し直しを、アプリケーションの実物で確かめる
- テスト：`tests/p1.rs`（印と絵の番号の組）、`tests/losses.rs`、`tests/robustness.rs`、AE_RemapTria の STS（`tests/data/remaptria_sjis.sts`、MIT）
- FORMATS.md：公式資料の再確認（version 11 は存在しないこと、CSP Ver.1.13.0 のリリースノート）、他のアプリケーションの対応表、手動検証のチェックリスト、今後の開発項目
- FORMATS.md：実物での確認を追記
  - CLIP STUDIO PAINT EX 5.1.5：macOS と Windows で同じ内容の XDTS がバイト単位で同じになること。version 10 のファイルも、このクレートの書き出しも読めるが、カメラの値は読み込みに使わないこと
  - 東映デジタルタイムシート v2.45.0：CELL 欄が `fieldId` 4 であること、TDTS・XDTS とも version 10 を書くこと、カメラ欄と作業伝票の形、兼用カット（`timeSheets`）とタブ（`timeTables`）

### 互換性のない変更

- `TimeTable::revisions` と `LossKind::Revisions` をやめました。1つの `timeSheet` の `timeTables` は、すべて `Sheet::tables` に入ります
- **`Sheet` は1つのカット**です。兼用カットのある TDTS は `tdts::cuts_from_str`（`Vec<Sheet>`）で読み、`tdts::cuts_to_string` / `cuts_to_value` で書きます。`tdts::from_str` と、形式を問わない `from_str` / `from_bytes` は、兼用カットのあるファイルを新しい `Error::Cuts(n)` で断ります。形式を問わずすべてのカットを読むには、新しい `xdts::cuts_from_bytes` / `cuts_from_str` を使います
- `timeSheets[]` が持つ知らないキー（`free` など）は、`TimeTable::sheet_extra` をやめて、カットの `Sheet::cut_extra` に保ちます
- TDTS の書き出しは、`Sheet` のタイムテーブルをすべて1つの `timeSheet` のタブとして書きます。以前はタイムテーブル1つにつき `timeSheet` を1つ書いていたので、XDTS など1カットの形式から来た複数のタイムテーブルは、今は1つのカットのタブになります
- `TimeTable` に `extra_fields`・`extra_headers`・`fps` が増えました。構造体リテラルには `..Default::default()` を付けてください
- `ditis::to_string` と `ditis::to_value` が `Result` を返します（`MAX_CELLS` を超えるシートは `Error::Unsupported`）
- `xdts::time_table_from_value` が `Result` を返します（`MAX_FRAMES` を超えるコマは `Error::Parse`）
- `MAX_FRAMES` を超える長さ・コマ番号を持つファイルは、どの形式でも `Error::Parse` になります
- TNZ：サウンド列が列を占め、末尾の名前のない列も中身があれば残るので、列の数と番号が変わることがあります
- TDTS の書き出しで、`fields` を `fieldId` の順に並べます。欄4から読んだシートは、以前は欄4・3・5の順でした
- XDTS の書き出しを CLIP STUDIO PAINT EX 5.1.5 の書き出しに合わせました（`tests/data/csp_5_1_5_*.xdts` とバイト一致）
  - **version**：カメラ位置があっても 5 を書きます（以前は 10）。`xdts::version()` は常に `xdts::VERSION` を返します。5.1.5 がカメラ位置入りのファイルを version 5 で書き出すためです
  - **キーの順**：`timeTables`, `version`, `header`。時間表は `duration`, `fields`, `name`, `timeTableHeaders`。欄・ヘッダ・コマは中身が先（`tracks` → `fieldId`、`names` → `fieldId`、`data` → `frame`）、トラックは `trackNo` → `frames`
  - **形**：`WriteOptions::pretty`（既定）は、キーと要素を1行に1つ、字下げなし、コロンの後に空白なし。ファイルの末尾に改行を付けません（`pretty: false` も同じ）
  - `json::Value::to_lines` を追加しました（この形で書く）

## 0.2.0

STS・DiTiS の読み書きと、OpenToonz のシーン（TNZ）の読み込みを加えた版です。`Format` に値を足したので 0.2.0 です。

### 互換性のない変更

- `Format` に `Ditis` を追加し、`#[non_exhaustive]` を付けました。`Format` を `match` している場合は `_` の腕が必要です

### 追加

- **DiTiS** の独自形式（`.ditis` / `.json`）の読み書き：`ditis::from_str` / `ditis::to_string`。モデルに無いもの（FPS、挿入・無効行、取り込み元の文書など）も保って書き戻し、DiTiS が書いた新規シートも XDTS から取り込んだシートもバイト単位で往復します
- **STS**（シラヘイタイムシート、DiTiS）の読み書き：`sts::from_bytes` / `sts::to_bytes`。DiTiS が書くファイルとはバイト単位で往復し、元のアプリの読み方（256 コマ以上、漢字を含む Shift_JIS（CP932）の列名）も読めます
- **TNZ**（OpenToonz / Tahoma2D のシーン）の読み込み：`tnz::from_str` / `tnz::from_bytes`。OpenToonz 自身の XDTS 書き出しと同じ解釈でセル欄を取り出し、セルマークから中割・原画の印を（`tnz::CellMarks`、`tnz::from_str_with`）、台詞列から台詞欄を読みます。番号のない1枚絵だけは OpenToonz の `"-2"` ではなく `1` にします
- `from_bytes`：STS・XDTS・TDTS・DiTiS・TNZ を中身の先頭で判別して読みます。`from_str` も DiTiS と TNZ を判別します
- `examples/convert.rs`：読める形式から書ける形式へ変換する例（`cargo run --example convert -- in.tnz out.xdts`）
- `FORMATS.md`：形式ごとの根拠・確かめたこと・限界。`tools/check-ditis.mjs` で DiTiS のコードとの突き合わせを再現できます（パッケージには含めません）
- `Error::Unsupported`：書き出す形式に置き場所がないものを、別の値に置き換えずに断るためのエラー

## 0.1.0

初めての公開版です。

### できること

- **XDTS** の読み書き。version 5（2018-11-29）と version 10（2022-12-06）の両方に対応し、書き出す version はシートの中身から決まります（カメラ位置があれば 10、なければ 5）
- **TDTS** の読み書き。アプリケーションが保存したシートを読んで書き戻すと、バイト単位で同じファイルになります
- セル欄・台詞欄・カメラワーク欄の3つすべて、リビジョン履歴、作業伝票、文字色、ダミーコマ、非公式拡張 p1（原画・中割参考のマーク）
- このクレートが知らないキーも捨てずに保ち、読んだ形式に書き戻します
- 依存クレートはゼロです。JSON の読み書きは同梱していて、テストのときだけ `serde_json` と突き合わせて検証しています

対応する Rust は 1.85 以降です。

### git のリビジョンから移行する場合

公開前に `git = "https://github.com/SehataKuro/xdts"` で使っていた場合は、次の変更があります。

**API**

- `Track::frames` の値が `String` から `Cell` になりました。`"1".into()` はそのまま使えます。そのコマの値だけが欲しいときは `Track::value_at` を使います
- `ValueTrack::frames` の値が `Vec<String>` から `Instruction` になりました。`["A", "おはよう"].into()` で作れます。`ValueTrack::at` は今までどおり値の並びを返します
- `Sheet`・`TimeTable`・`WorkSlip` にフィールドが増えました。構造体リテラルには `..Default::default()` を付けてください
- `Sheet` と `TimeTable` は `PartialEq` のみで、`Eq` ではなくなりました（保持する未知のキーが JSON の値で、浮動小数点を含むため）
- `Error` に `#[non_exhaustive]` を付けました。`match` には `_` の腕が必要です

**書き出し**

- TDTS は version 10・LF・インデント4で書きます。以前の版は version 7・CRLF・インデント2でした
- TDTS のヘッダのキーは `showHeadDummy` です。以前の版は存在しないキー `showHeaderDummy` を書いていました
- TDTS の `books` は書かなくなり、`free`・`headDummykomas`・`footDummykomas` を書くようになりました
- XDTS のキーは、ファイルが持っている順（`timeTables`、`version`、`header`、中身の後に番号）で書きます。以前の版はアルファベット順でした
- `cut` と `scene` は書かれた値をそのまま書きます。以前の版は数字だけに削っていました（`C-112` → `112`）。数字だけにしたい場合は `xdts::header_number` を使ってください

**読み込み**

- JSON は RFC 8259 に沿って厳密に読みます。`+1`、`01`、存在しないエスケープ、文字列中の生の制御文字は拒否します
- 入れ子が128段を超えるファイルはエラーになります。以前の版は1,000段ほどでスタックを使い果たし、プロセスごと落ちていました
