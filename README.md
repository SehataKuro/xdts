# xdts

アニメのタイムシートを **XDTS / TDTS / STS / DiTiS** として読み書きし、**OpenToonz のシーン（TNZ）** からタイムシートを読み出す Rust クレートです。**依存クレートはゼロ**で、JSON の読み書きも同梱しています。

- **XDTS**（eXchange Digital Time Sheet、セルシス＋東映アニメーション、2018）— CLIP STUDIO PAINT や OpenToonz が読み書きする交換用形式。version 5（2018-11-29）と version 10（2022-12-06）の両方を読み、書き出しは CLIP STUDIO PAINT と同じ version 5（[XDTS の2つの version](#xdts-の2つの-version)）
- **TDTS** — 東映アニメーション デジタルタイムシートのネイティブ形式。XDTS に似ていますが**同じではありません**
- **STS** — シラヘイタイムシートのバイナリ形式。今は DiTiS が読み書きしています（[STS](#sts)）
- **DiTiS** — DiTiS の独自形式（`.ditis` / `.json`）。セル欄と FPS を読み書きし、このクレートがモデルに持たないもの（挿入・無効行、取り込み元の XDTS / TDTS など）も**そのまま保って書き戻します**（[DiTiS](#ditis)）
- **TNZ** — OpenToonz / Tahoma2D のシーンファイル。**読み込みのみ**で、OpenToonz 自身の XDTS 書き出しと同じ解釈でセル欄を取り出します（[OpenToonz のシーン](#opentoonz-のシーンtnz)）

形式が分からないファイルは `xdts::from_bytes` に渡せば、中身の先頭で判別して読みます（拡張子は見ません）。兼用カットのある TDTS も来るかもしれないときは、すべてのカットを返す `xdts::cuts_from_bytes` を使います（[カットとシート](#カットとシート)）。

```toml
[dependencies]
xdts = "0.3"
```

API ドキュメントは [docs.rs/xdts](https://docs.rs/xdts) にあります。

## 使い方

```rust,no_run
use xdts::{Sheet, TimeTable, Track};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sheet = Sheet {
        cut: "12".into(),
        tables: vec![TimeTable {
            name: "cut012".into(),
            duration: 24,
            columns: vec!["A".into()],
            tracks: vec![Track {
                frames: vec![
                    (0,  "1".into()),
                    (12, "2".into()),
                    (24, xdts::NULL_CELL.into()),   // × でトラックを閉じる
                ],
            }],
            ..TimeTable::default()
        }],
        ..Sheet::default()
    };

    std::fs::write("cut012.xdts", xdts::xdts::to_string(&sheet, &Default::default()))?;
    std::fs::write("cut012.tdts", xdts::tdts::to_string(&sheet, &Default::default()))?;

    // 読み込みは拡張子ではなく先頭行で判別します
    let back = xdts::from_str(&std::fs::read_to_string("cut012.tdts")?)?;
    assert_eq!(back.cut, "12");
    Ok(())
}
```

## モデル

シートは**変化点の列**です。これは両形式がファイルに持っている形そのもので、あるコマの内容は「直前の変化点が言ったこと」です。

```rust,ignore
pub struct Sheet       { cut, scene, episode, operator: String, tables: Vec<TimeTable>,
                         work_slip: WorkSlip,                     // 作業伝票
                         show_head_dummy: bool, font_colors: Vec<[u8; 3]>,
                         version: u32,                            // 読んだ TDTS の version
                         read_from: Option<Format>,               // 読んだ形式
                         extra: Extra, header_extra: Extra,       // 知らないキー
                         cut_extra: Extra }                       // TDTS の timeSheets[] の知らないキー
pub struct WorkSlip    { memo: String, processes: Vec<Process>, works: Vec<Work>, extra: Extra }
pub struct TimeTable   { name, duration, columns, tracks,        // セル欄
                         cell_field: u32,                        // セル欄の欄ID（0 か 4）
                         dialogue: Field, camera: Field,         // 台詞欄（3）、カメラワーク欄（5）
                         color: u32, direction: String,          // シートの色、欄の上の指示
                         fps: Option<f64>,                       // FPS（TNZ・DiTiS だけが持つ）
                         extra: Extra,                           // 知らないキー
                         extra_fields: Vec<json::Value>,         // 読まない欄（丸ごと）
                         extra_headers: Vec<json::Value> }       // その欄のヘッダ
pub struct Track       { frames: Vec<(usize, Cell)> }             // (コマ番号, セル)
pub struct Cell        { value: String, options: Vec<String>,     // 値＋p1のマーク
                         font_color: u32 }                        // セルの文字色
pub struct Field       { columns: Vec<String>, tracks: Vec<ValueTrack> }
pub struct ValueTrack  { frames: Vec<(usize, Instruction)> }      // (コマ番号, 指示)
pub struct Instruction { values: Vec<String>, font_color: u32 }   // 値の並び＋文字色
pub type   Extra       = Vec<(String, json::Value)>;
```

「1コマ1セル」で考えるアプリケーションは、書き出すときにこの形へ変換します。`Track::at(frame)` でそのコマのセル、`Track::value_at(frame)` で値だけを引けます。`Cell` は `"1".into()` で作れるので、マークを使わないかぎり値の文字列を書くだけで済みます。

セル欄は1コマにつき値が1つなので `Track`、台詞欄とカメラワーク欄は値が並ぶので `ValueTrack` です（`["A", "おはよう"].into()` で1つの指示になります）。並びの順序は仕様書の通りで、台詞欄は〈キャラクター名、台詞〉の1〜2個、カメラワーク欄は〈指示、カメラ位置 X、Y、倍率、回転角、カメラ中心 X、Y〉の1〜7個です。足りない分は埋めません。

セルの値は動画番号そのものか、次の特殊文字列です。

| 定数 | 意味 |
|---|---|
| `NULL_CELL` | × — ここから空セル |
| `TICK_1` | ○ — 中割 |
| `TICK_2` | ● — リバースシート |
| `HYPHEN` | 直前の指示を継続 |

## XDTS の2つの version

公開されている仕様書は2つあり、違いは**1点だけ**です。

| version | 仕様書 | 追加点 |
|---|---|---|
| 5 | *XDTS File Format*（2018-11-29） | — |
| 10 | *XDTS File Format*（2022-12-06） | カメラワーク欄がカメラ位置を持てる |

つまり 2022年版は 2018年版の `version` を `[5, 10]` に広げ、カメラワーク欄の `values` を「指示だけ」から「指示＋数値6つ」にしたものです。

ただし書き出しは、カメラ位置があっても **version 5** です。CLIP STUDIO PAINT EX 5.1.5 が、カメラ位置の入ったファイルを `"version": 5` で書き出すためです（`tests/data/csp_5_1_5_camera.xdts`）。形式を作ったアプリケーションと同じ書き方にし、すべてのリーダーが持つ version にそろえています（`xdts::version()` は常に 5 を返します）。仕様書はカメラ値と version 10 を結びつける規則を書いておらず、CSP Ver.1.13.0 のリリースノートからは、古い CSP でも開けるように 5 のままにしていると読めます。CSP 5.1.5 は version 10 のファイルも同じように読みますが、XDTS のカメラ値はどちらの version でも読み込みに使いません（FORMATS.md の「読み戻し」）。読み込みは両方を受け付け、知らない version も拒否しません。

**version 11 は公式の version ではありません。** 公式のダウンロードページ（[celsys.com/xdts](https://www.celsys.com/xdts/)）が配っているのは今も 2022-12-06 版の仕様書（PDF の更新日 2022-12-05）で、そのスキーマは `"enum": [5, 10]` です。`XDTSFileFormat_ver11_*.pdf` は存在しません（404）。CLIP STUDIO PAINT のリリースノートにも XDTS の version を上げたという記述はありません。公開されている中で 11 を書いていたと分かっているのは **DiTiS の初期版**（コミット `295b38e`〜`cef38d4` の前、2026-02〜10）で、DiTiS 自身の FORMATS.md も今は「DiTiS 独自の 11」と呼んで 5 / 10 に直しています。その版はセルに DiTiS 自身の記号（`×` `○` `●` `-`）をそのまま書き、値のある全コマに変化点を置いていました。

**11 は DiTiS 初期版だけのもので、DiTiS 自身が取り消しています。** ほかに 11 を書くアプリケーションは確認されていません。DiTiS 初期版の書き出しが持っていた中身の無いキー（`comas`・`komas`・`tableHeader`・`tableHeaders`・`timeLineHeaders`・`timeTableData`）は、東映デジタルタイムシート（v2.45.0）が CELL 欄から書き出した XDTS とまったく同じで、DiTiS はこのアプリの書き出しを手本にしていましたが、手本の v2.45.0 が書くのは 10 です。11 は DiTiS が独自に付けた番号で、新しく 11 を書くファイルを作るべきではありません。

version 11 のファイルも、ほかの未知の version と同じく**書かれたとおりに**読みます。DiTiS 初期版のファイルではセルに `×` などがそのまま文字として残りますが、いまの DiTiS で開き直せば DiTiS 自身が直します（`encodeTimesheetValue`）。

欄は3つとも読み書きします。`fieldId` 0（セル）は常に、3（台詞）と 5（カメラワーク）はシートが持っているときに書き出します。

## 非公式拡張 p1

公式仕様ではない拡張を1つだけ扱います。[XDTS-uext](https://github.com/shun-iwasawa/XDTS-uext)（スタジオポノックの拡張版1、作者は OpenToonz 開発者の岩澤俊氏）が追加した、**セルに付くマーク**です。

| 定数 | 意味 |
|---|---|
| `OPTION_KEYFRAME` | 原画 — 数字を丸で囲む |
| `OPTION_REFERENCEFRAME` | 中割参考 — 数字を三角で囲む |

```rust
use xdts::{Cell, OPTION_KEYFRAME};

let cell = Cell::marked("1", [OPTION_KEYFRAME]);
```

セルの `data[]` に `options` 配列として入り、ドキュメント直下に `subversion: "p1"` が付きます。**どちらも公開スキーマには無いキーです**。そこで version と同じ扱いにしています——マークが1つも無ければどちらのキーも書かず、出力は公式仕様そのままです。マークが1つでもあれば、ファイルはどの拡張がそれを書いたのかを名乗る必要があります。`xdts::subversion()` がそれを判断します。

これは OpenToonz 本体が読み書きしているキーで（セルマークの保存先です。OpenToonz のコミット `2ab05f88`、2024-12-23）、推測ではありません。p1 とカメラ位置は無関係で、両方を持つシートは version 5 と `subversion: "p1"` を書きます。**Tahoma2D の XDTS 入出力は p1 を取り込む前の版**（最後の取り込みが 2024-02-02）で、`options` も `subversion` も読み書きしません。

マークは絵の番号と同じ変化点に付くので、同じ番号に別のマークを付けること、同じ絵をもう一度指定すること、マークの付いていない値と並べることのどれも、そのまま往復します（`tests/p1.rs`）。知らない `options` の値も文字列として保ちます。どのコマを原画・中割参考・中割指示とみなすか（たとえば CLIP STUDIO PAINT の中割ラベルとセル指定の組み合わせから判定する処理）は、このクレートではなく呼び出し側の仕事です。このクレートは判定の結果を `OPTION_KEYFRAME` / `OPTION_REFERENCEFRAME` / `TICK_1` として正しく保つ側です。

TDTS には書き出しません。TDTS は別の形式で、東映 DTS がこのキーを知っているという根拠が無いためです（読み込み時は落ちます）。

## キーの順序

キーは**アプリケーションのファイルが持っている順**に書きます。これはアルファベット順でも仕様書のプロパティ順でもありません。

| | XDTS（CLIP STUDIO PAINT EX 5.1.5 の順） | TDTS（アルファベット順） |
|---|---|---|
| 直下 | `timeTables`, `version`, `header` | `timeSheets`, `version` |
| `timeTables[]` | `duration`, `fields`, `name`, `timeTableHeaders` | `color`, `direction`, `duration`, `fields`, … |
| `fields[]` | `tracks`, `fieldId` | `fieldId`, `tracks` |
| `tracks[]` | `trackNo`, `frames` | `frames`, `trackNo` |
| `frames[]` | `data`, `frame` | `data`, `frame` |
| `timeTableHeaders[]` | `names`, `fieldId` | `fieldId`, `names` |

XDTS の書き出しの形も 5.1.5 と同じです。キーと要素を1行に1つずつ、字下げなし、コロンの後に空白なし、閉じ括弧の後に改行なしで書きます（`WriteOptions::pretty`、既定）。`pretty: false` は1行にまとめます。

JSON にとっては無意味な差ですが、アプリケーションが保存したシートと diff が取れないファイルは信用しにくくなります。根拠は**実際のアプリケーションが書いたファイル**です——TDTS は東映 DTS が保存したシート（`tests/data/saved_v10.tdts`）、XDTS は CLIP STUDIO PAINT EX 5.1.5 が架空のキャンバスから書き出した3枚（`tests/data/csp_5_1_5_*.xdts`）で、どれも読んで書き戻すと**バイト単位で一致**することを検証しています。

XDTS を組み立てるツールは、別の順と形で書くことがあります（`version`, `header`, `timeTables` の順で、番号が中身より先、字下げ2）。そういう文書も読めますが、書き出しはこれに合わせていません。以前は `tests/data/csp_v5.xdts` をその例として置いていましたが、**アプリケーションの書き出しではなくツールの出力**だったので、形式の根拠にならないものとして外しました。

`tests/data/synthetic_v5.xdts` は別のエディタが書いた架空のサンプルで、根拠にはしていません。キーの並びはたまたま 5.1.5 と同じですが、それを示すのはアプリケーションのファイルです。`synthetic_v7.tdts` が `showHeaderDummy` という保存シートに無いキーを持っているように、エディタの出力はその形式の根拠にはなりません。

## 2つの形式の違い

**TDTS は「ヘッダ行だけ違う XDTS」ではありません。** ここを間違えると、どのリーダーも受け付けないファイルができます。

| | XDTS | TDTS |
|---|---|---|
| `version` | 書き出しは 5（読むのは 5・10） | **10** |
| シートの入れ物 | 直下の `timeTables` | **`timeSheets` で包む**（1つが1カット） |
| 書き出し | LF・字下げなし・末尾に改行なし（CSP 5.1.5 と同じ） | LF・**インデント4**・末尾に改行 |
| `data[]` | `id`, `values` | **`fontColorId`** が付く |
| 包み | — | `timeSheets` の中に **`free`** が並ぶ |
| `timeTableHeaders` | 書いた欄だけ | **0〜5 の全欄** |
| シートヘッダ | `cut`, `scene` | `episode`, `showHeadDummy`, `timeTableFontColors`, `workSlip` が付く |
| タイムテーブル | `duration`, `fields`, `name`, `timeTableHeaders` | `color`, `direction`, `headDummykomas`, `footDummykomas` が付く |

改行は **LF、BOM なし、インデントは4スペース**です。これはアプリケーションが実際に保存したシートを確認した結果で、以前このクレートが CRLF で書いていたのは誤りでした。読み込みは CRLF も BOM も受け付けます。

TDTS の version 5 は古い形式で、`timeTables` が直下にあり包みがありません。`from_str` はどちらも読みます。

### カットとシート

TDTS の `timeSheets[]` の1つ1つは**カット**です。最初のカットと、[タイムシート]→[兼用カット追加] で足した**兼用カット**が1つずつ並び、それぞれが自分のヘッダと `free` を持ちます。

1つの `timeSheet` の中の `timeTables` は、**そのカットのシート**です。アプリケーションの画面では `sheet1`, `sheet2`, … のタブ（タブの `+` で足す）で、どれも同じように編集でき、XDTS にはそのとき表示しているタブが書き出されます。並びはタブの並びです。同じファイルに保存し直しても、どちらも増えません。

兼用カットは**カットごとに自分のヘッダ**（カット番号・シーン・話数・作業伝票）を持ちます。そこでこのクレートは、**1つのカットを1つの `Sheet`** とし、そのタブを `Sheet::tables` に読みます。

- `xdts::cuts_from_bytes` / `cuts_from_str` は、形式を問わずファイルのすべてのカットを `Vec<Sheet>` で返します（兼用カットのある TDTS はカットの数だけ、ほかのファイルは1つ）。兼用カットのあるファイルが来るかもしれないときは、これを使ってください
- `tdts::cuts_from_str` は TDTS のすべてのカットを返し、`tdts::cuts_to_string` はそれを1ファイルに書き戻します。カットの `timeSheets[]` が持つ知らないキー（`free` など）は、そのカットの `Sheet::cut_extra` に保ちます
- `tdts::from_str` / `to_string` は1カットのファイル用です。兼用カットの無いファイル（これまでのファイルはすべてこれ）はこれまでどおり読めます。**兼用カットのあるファイルは `Error::Cuts` で断ります**。1つ目のカットだけを返すと、残りのカットが黙って落ちるからです。形式を問わない入口（`xdts::from_str` / `from_bytes`）も同じです
- XDTS はファイルに1つのヘッダしか持たないので、1カット＝1ファイルです。兼用カットのある TDTS は、カットの数だけ XDTS にします（`examples/convert` は `out_1.xdts`, `out_2.xdts`, … と書きます）。アプリの [Xdtsファイルを一括で書き出す] もカットごとにファイルを書きます

これは東映デジタルタイムシート v2.45.0 で、兼用カット・カット番号・タブを足して保存したファイルで確かめました（`incoming/tdts/kenyou/`。そのうち2枚が `tests/data/tabs_v10.tdts` と `tests/data/cuts_v10.tdts`）。以前の版は第三者の記述（DiTiS エディタの FORMATS.md）に従って、最後以外のタブを「最後のタブの過去のリビジョン」（`TimeTable::revisions`）として読んで XDTS への変換で落とし、最初のカットのヘッダをすべてのカットに書いていました。

アプリの一括書き出しは「作業中のシートと、ほかの兼用カットの**最新**のシート」を書くので、アプリはカットごとに「最新」のタブを区別しています。どのタブがそれにあたるかはまだ確かめておらず、このクレートはすべてのタブを同じに扱います。中身の無いシートは `fields` キーそのものが無い形で保存され、このクレートもそう書き戻します。

`episode` と `direction`（`◇PAN A→B 全尺` のような、欄の上に書かれる指示）は TDTS に置き場所があり XDTS にはないので、**XDTS で往復させると落ちます**。TDTS では読んだものをそのまま書き戻します。`name` も同じで、呼び出し側が持っている名前を連番で上書きしません（名前が空のときだけ、アプリケーション自身の `sheet1`, `sheet2`, … を書きます）。`operator` は XDTS では `operatorName` に書きますが、これは公開スキーマに無いキーです（未知のキーは受け付けられます。空なら書きません）。

セル欄は、新しく作るシートではどちらも `fieldId` 0 です。ただし TDTS には**セル欄が2つ**あります。CLIP STUDIO PAINT Ver.1.13.0（2022-12-06）のリリースノートに「Windows版 東映アニメーションデジタルタイムシートのアップデートに伴い動画欄（CELL欄）が追加」とあり、ACTION 欄のほかに動画欄があること自体は公式の記述です。それが `fieldId` 4 であること、両方に値があるとアプリケーションは欄4を優先して表示することは、ある変換実装の記述によります。そこで**欄4に何か入っていればそちらから読み**、`cell_field` に覚えて**読んだ欄に書き戻します**。**読まなかったほうの欄（欄4から読んだときの欄0、つまり ACTION 欄）も捨てずに** `TimeTable::extra_fields` に丸ごと保ち、TDTS に書き戻します。以前の版はこれを捨てていて、両方の欄を使ったシートを TDTS で保存し直すと ACTION 欄が空になっていました。`tests/data/` の実物は欄0にセルがあり欄4は空なので、この挙動は手で組んだファイルでテストしています。

TDTS が持っていて XDTS が持たないもの——`episode`、`direction`、`color`、セルの文字色（`fontColorId`）、`showHeadDummy`、**作業伝票**（メモ・担当者・枚数）——は、TDTS で読んで TDTS で書くかぎり保たれます。XDTS を経由すると落ちます（何が落ちるかは書く前に `Sheet::losses` で分かります。[変換で失われるもの](#変換で失われるもの)）。

作業伝票は、空であっても**フォーム全体**（3つの `processes`、2つの `works`、各7トラック）を書き出します。モデルが短ければ空で埋めます——フォームが欠けたファイルはこの形式ではないからです。

### version

読み込んだ version を覚えていて、**書き戻すときに同じ番号を書きます**（7以上の場合）。version 7 のファイルを黙って 10 にすると、それを書いたアプリケーションで開けなくなる可能性があるためです。実物の version 7 シートが 10 とキー構成で違うという根拠は無いので、番号だけを尊重します。

version 5 は形が違い（包みが無く `timeTables` が直下）、このクレートは**読めますが書けません**。したがって version 5 のファイルは 10 として書き出されます。これは意図した格上げで、`timeSheets` の包みに `version: 5` と書くのは——このクレートが存在する理由そのものの間違いです。

公開仕様に FPS の属性はありません。XDTS・TDTS のシートの `TimeTable::fps` は `None` で、24fps として読まれます。

`cut` と `scene` は公開スキーマでは `\d{1,4}` ですが、**書かれた値をそのまま出力します**。JSON Schema の `pattern` はアンカーなしの検索なので `C-112` も `12345` もこのパターンを満たしますし、数字を1つも含まない値の場合は空文字列にしても（`""` も `\d{1,4}` にマッチしないので）適合にはならず、番号だけが失われます。実際、東映デジタルタイムシートは空の `cut` と `scene` を保存します（アプリケーションが保存した `tests/data/tabs_v10.tdts`）——アプリケーション自身が、このパターンが拒否する値を書いているわけです。仕様より厳しいリーダーに拒否されるのは目に見えて直せますが、カット番号が黙って書き換わるのは直せません。数字だけに落としたい場合は `xdts::header_number()` を呼んでください。

## 知らないキー

このクレートが知らないキーは、捨てずに `Extra` に**読んだ順のまま**保ち、書き出すときに戻します。対象は、新しいキーが実際に現れてきた5つの階層——文書の最上位、TDTS の `timeSheets[]` の各要素、ヘッダ、作業伝票、タイムテーブル——です。

これまでに直したものの大半——`direction`、シート名、色、ダミーコマ、作業伝票——は、どれも「知らないキーを黙って捨てる」という同じ間違いでした。見つかるたびに1つずつモデルに場所を作ってきましたが、実物のシートとのバイト一致は「そのシートにあったキーを全部知っている」ことしか保証しません。まだ見つかっていないキーのための場所が `Extra` です。

- **戻す位置**：TDTS ではアルファベット順の位置（保存されたシートはどの階層でもアルファベット順です）。XDTS は順序がアルファベット順ではないので、そのオブジェクトの末尾です。
- **何を「知らない」とみなすか**：その形式の書き手がモデルから書くキー以外すべてです。したがって、このクレートが読みはするがその形式では書かないキー（XDTS ファイル中の `direction` など）も保ちます。
- **形式をまたがない**：保ったキーは、読んだ形式にだけ書き戻します（`Sheet::read_from`）。TDTS の `books` が XDTS に紛れ込むことはありません。
- `free` もこの仕組みで扱います。中身があれば保ち、無ければアプリケーションと同じく空の `free` を書きます。

**欄**も同じ扱いです。このクレートが読まない `fields[]` の要素——モデルに無い `fieldId`（TDTS の欄1・2や、XDTS ファイルにある欄4など）と、TDTS で読まなかったほうのセル欄——は丸ごと `TimeTable::extra_fields` に、そのヘッダは `extra_headers` に保ち、読んだ形式にだけ書き戻します。TDTS のヘッダのうちアプリケーションの既定と同じものは保ちません（読み直しても同じシートになるように）。

読む欄の中（トラック、フレーム、`data` の要素）に知らないキーがあっても、それは保ちません。仕様で形が決まっていて実物に新しいキーが現れたことがなく、変化点を編集したときにどの値に付いていたキーなのかを決められないためです。

保ったキーは JSON の値で、JSON には浮動小数点があるため、`Sheet` と `TimeTable` は `PartialEq` であって `Eq` ではありません。

## 変換で失われるもの

形式ごとに持てるものが違うので、別の形式に書くと何かが落ちることがあります。`Sheet::losses(Format)` は、**書く前に**、そのシートが実際に持っているもののうち書き先に置き場所のないものを一覧にします。持っていないものは挙げません（台詞の無いシートを STS に書いても「台詞が失われる」とは言いません）。

```rust
use xdts::{Format, Sheet, TimeTable};

let sheet = Sheet {
    episode: "7".into(),
    tables: vec![TimeTable { duration: 24, ..TimeTable::default() }],
    ..Sheet::default()
};
for loss in sheet.losses(Format::Xdts) {
    // loss.kind は LossKind（Episode、Dialogue、Marks、Fps("30")、Keys(["timesheetSource"]) …）
    // loss.table / column / frame は場所（0始まり）、loss.refused は書き出し自体が断られるか
    eprintln!("{loss}"); // XDTS has no place for the episode; left out
}
```

- **構造化されています**。`LossKind` で種類、`table`・`column`・`frame` で場所、`refused` で「落として書く」か「書き出しが `Error::Unsupported` で断る」かが分かります。`Display` は人が読む文で、コマと列を1から数えます
- **書き出しと一致します**。どの形式でも「`refused` を含む」と「書き出しが失敗する」が一致することを、数千のシートで確かめています（`tests/losses.rs`）
- 読んだ形式に保っていたキーや欄は、別の形式に書くと落ちるので、**キー名で**挙げます（DiTiS の `timesheetSource` など）
- **FPS** は、24 以外のシートを XDTS・TDTS・STS に書くときだけ挙げます。この3形式は FPS を持たず、24fps として読まれるからです（DiTiS も、24 以外のシートを XDTS・TDTS に保存しません）
- DiTiS と STS は全コマに値を持つ形式なので、**同じ絵をもう一度指定した**こと（保持との区別）を表せません。これも `Repeated` として挙げます
- 厳格に変換したい呼び出し側は、一覧が空でなければ書かない、とすれば済みます。既存の書き出し関数の挙動は変えていません

`cargo run --example convert -- [--strict] in out…` はこの一覧を標準エラーに出し、`--strict` では1つでも失われる出力を書きません。

## STS

シラヘイタイムシートの `.sts` です。元のアプリケーションは配布サイトが閉鎖されていて、仕様書もありません。そこで、いま残っている2つの実装——元のアプリが保存したファイルを読む **remaping**（`lib_STS.js`）と、いま `.sts` を書いている **DiTiS**——が一致するところを形式とし、食い違うところは両方を受け付ける読み方にしています。

```text
0     1     0x11（続く名前の長さ）
1     17    "ShiraheiTimeSheet"
18    1     列数
19    2     コマ数（リトルエンディアン）
21    2     予約（0）
23    2×列×コマ  セル。列ごとに、1コマ1つの u16（動画番号、0 は空）
…     列名。長さ1バイト＋その長さのバイト列、を列の数だけ
```

食い違いは3つで、どれも DiTiS の読み方が remaping の読み方の特殊な場合になっています。

- **コマ数**：remaping は 19 から u16、DiTiS は 19 の1バイト（20 に 0 を書く）。DiTiS は 255 コマを超えるシートを扱えません
- **セル**：remaping は u16、DiTiS は下位バイト（上位に「type」0 を書く）
- **列名**：元のアプリは日本語 Windows のもので remaping は Shift_JIS、DiTiS は UTF-8。**UTF-8 として正しければ UTF-8**（ASCII の名前はどちらとしても同じ）、そうでなければ Shift_JIS として読みます。Shift_JIS は日本語 Windows のもの（CP932、NEC・IBM 拡張を含む）で、**漢字も読めます**。変換表は Python の `cp932` コーデックから `tools/gen-cp932.py` で生成してクレートに同梱しているので、依存はゼロのままです。書き出しは UTF-8 です

STS が持てるのは**1シート分の動画番号だけ**です（1〜65535 または空）。カット番号・FPS・台詞・カメラ・中割記号・文字付きの番号はありません。そのため `sts::to_bytes` は、書けないものを別の値に置き換えずに `Error::Unsupported` で断ります——タイムテーブルが1つでないシート、`a0001`・`1a`・`0` のような番号、256 列以上、255 バイトを超える列名、65535 コマを超えるシートです。`SYMBOL_HYPHEN` と中割記号 ○● は OpenToonz の読み方と同じく直前の番号を続け、記号そのものは残りません。256 コマ以上のシートはここと remaping では正しいファイルですが、DiTiS では開けません。

## DiTiS

DiTiS の独自形式は、ヘッダ行のない JSON です（DiTiS の `buildDitisJson` / `loadSheetData`）。

```json
{ "version": "1.0",
  "sheets": [{ "name": "Sheet1", "fps": 24, "layers": ["A", "B"], "frames": 144,
               "framePageSize": 144, "data": [["1", "1", "2"]],
               "insertedFrames": [], "disabledFrames": [] }] }
```

交換形式と違い、**列はコマごとの値を全部持ちます**（`"1", "1", "2"` は1が2コマ、次に2）。列は最後の値で、列の並びは最後の空でない列で切れます。値は DiTiS 独自のもので、絵の番号、`×`（明示した空）、`○` `●`（中割）、`""`（何もない）、古い版が「前のコマと同じ」の意味で書いていた `-` です。`layers` が `{id, name}` で `data` がコマ・列 ID で引く形の古いファイルも読みます。

- **読み込み**は DiTiS 自身の XDTS 書き出し（`buildTimesheetTable`）と同じく変化点に直します。`×` と `""` はどちらも `SYMBOL_NULL_CELL`、`○` `●` は `SYMBOL_TICK_1` / `SYMBOL_TICK_2`、`-` は `SYMBOL_HYPHEN` です
- **書き出し**は DiTiS の取り込み（`importExchangeTimesheet`）と同じく、各値を次の変化まで埋めます（空は `×`、`SYMBOL_HYPHEN` は続けている番号）。ただし列の**末尾の空は書きません**（DiTiS 自身がそう保存します）
- **バイト単位の往復**：DiTiS から読んだシートは、モデルが持つキー（`name`・`fps`・`frames`・`layers`・`data`）も含めた**全キーをファイルの順で** `TimeTable::extra` に保ち、その順で書きます（モデルが持つキーの値はモデルから書きます）。`data` はセルが変わっていない間は**読んだまま**書き戻すので、空のコマが `×` だったか `""` だったか、`-` だったかも残ります。セルを変えると `data` はモデルから書き直します
- **FPS** は `TimeTable::fps` に読み、書き出すときはモデルの値を書きます。FPS を持たない形式から来たシートは 24 を書きます
- **モデルに無いもの**——ページの長さ、挿入・無効行、メモ、そして `timesheetSource`（取り込み元の XDTS / TDTS 文書。DiTiS が編集できない台詞・カメラ・色はここに残っています）——は `TimeTable::extra` と `Sheet::extra` に読んだまま保ち、**DiTiS の形式にだけ**書き戻します。DiTiS 以外から来たシートは、新規の DiTiS シートと同じもの（1ページ、挿入・無効行なし）を付けて書きます
- DiTiS が持つのはセル欄だけなので、シートの台詞欄・カメラ欄と p1 の印は書きません
- DiTiS は全コマに値を持つので、ファイルの大きさは「コマ数×列数」です。数百バイトの XDTS でも百万コマ・数千列を名乗れるため、書き出しは先に必要な値の数を数え、`ditis::MAX_CELLS`（1,000万）を超えるシートは組み立てる前に `Error::Unsupported` で断ります。そのため `ditis::to_string` / `to_value` は `Result` を返します

**DiTiS のコードそのものを Node で動かして**確かめています。DiTiS が書いた新規シートはバイト単位で同じに戻り、XDTS に書き出した変化点も DiTiS 自身の書き出しと一致します。DiTiS が XDTS から取り込んだシートも、バイト単位で同じに戻ります。`tests/data/ditis_*.ditis` はこのとき DiTiS のコードが書いたファイルです。

## OpenToonz のシーン（TNZ）

`.tnz` は OpenToonz / Tahoma2D のシーン全体（カメラ、出力設定、レベルファイルの場所、ペグバー、エフェクト）ですが、ここで読むのは交換用タイムシートに置き場所のある部分——**各列が各コマにどの絵を出しているか**——だけです。読み方は **OpenToonz 自身の XDTS 書き出し**（`toonz/sources/toonz/xdtsio.cpp`）に合わせていて、同じシーンから OpenToonz が書き出す XDTS と同じシートになります。

- 列はトップの Xsheet の順で、何かを持っている最後の列まで（書き出しの `getFirstFreeColumnIndex` と同じ）。どの列も1列を占めます。サウンド列も OpenToonz ではセル列（`TXshSoundColumn` は `TXshCellColumn` の派生）で、書き出しでは空の列になります。以前のこのクレートはサウンド列を詰めていたため、その後ろの列が1つずつ左にずれていました
- 列名は**列の名前ではなく、その列が最初に出しているレベルの名前**です。同じ列にある別のレベルのセルは空として書きます。絵のレベルもサブ Xsheet も出していない列（パレット、エフェクト、台詞）は空の列です
- 番号はフレーム番号から桁埋めを除き、文字があれば付けます（`0001` → `1`、`0012a` → `12a`）
- **ここだけは意図して書き出しと違います**：番号のない1枚絵（ファイル中の `-`、`.tif` 1枚など）は `1` です。OpenToonz は「番号なし」の内部値 −2 をそのまま `"-2"` と書き出し（`xdtsio.cpp` の `fid2Str`）、他のアプリケーションはそれを −2 番の絵として読んでしまうためです
- 途中から始まる列は 0 コマ目に ×、どの列も最後のセルの次のコマに × が付きます（書き出しと同じ）
- 長さは出力範囲が設定されていればその範囲、なければシーンの長さです

- 中割（○●）と原画・中割参考の印は、書き出しと同じく**セルマーク**から読みます。どの印が何を表すかはファイルになく書き出しダイアログで選ぶものなので、`tnz::CellMarks` で指定します。既定値はダイアログの既定値（既定のマーク一覧で青＝○、紫＝●、赤＝原画、緑＝中割参考）で、`CellMarks::NONE` なら印を読みません。○● は前の絵が続いているコマで、原画・中割参考は絵が始まるコマで読み、原画・中割参考があると XDTS 書き出しが p1 を名乗ります

書き出しが持たないものとして、**台詞**も読みます。台詞列（サウンドテキスト列）は台詞欄の列になり、列名（なければレベル名）を話者として、台詞の始まるコマに〈話者、台詞〉、続くコマに `SYMBOL_HYPHEN` を置きます。この並べ方は手元で唯一台詞を持つシート `tests/data/synthetic_v5.xdts`（別のエディタの架空のサンプル）に倣ったもので、アプリケーションが期待する形だという根拠ではありません。台詞列はセル欄でも書き出しと同じく空の列を1つ占めます。

FPS は出力設定（`<output name="main"><fps>`）から `TimeTable::fps` に読みます。DiTiS に書けば、その FPS になります（以前は読まずに 24 と書いていました）。

読まないもの：サブ Xsheet の中身、カメラ（`<pegbar id="Camera1">` のキーフレーム。XDTS のカメラワーク欄は指示の文字列で、数値から PAN などへの対応を決める根拠がありません。OpenToonz 自身の書き出しもカメラを扱いません）。タイムテーブル名は空です——OpenToonz はシーンのファイル名を使いますが、それはファイルの中にありません。

**Tahoma2D 固有の保存内容は読めません。** Tahoma2D は空きコマを直前の絵の続きとして表示する「暗黙のホールド」（シーンには保存されず、環境設定 `EnableImplicitHold` で決まる）、ストップフレーム（セルとして `x`）、列のループ（`<loops>`）を持ちますが、このクレートはどれも解釈しません。Tahoma2D のシーンでは、空きコマが × になり、`x` が絵の番号として読まれます。Tahoma2D の XDTS 書き出しのセルマークの既定も OpenToonz と違います（○ が 0、● が 1）。

ファイルは OpenToonz の `TOStream` が書いたもので、XML に見えますが XML ではありません（`&` や `<` がエスケープされず、テキストはバックスラッシュでエスケープした引用符付き文字列を含むトークン列で、2回目に出てくるオブジェクトは `<level id='9'/>` のような参照です）。そのためこの形式専用の読み取りを持っています。

**書き出しには対応しません。** 開けるシーンには、そこに書かれたレベルファイルが必要で、交換用タイムシートはそれを持っていないからです。OpenToonz は XDTS を直接読めます。

`tests/data/synthetic.tnz` は OpenToonz が保存する形で書いた架空のシーンです。OpenToonz の公式サンプルシーン（[opentoonz_sample](https://github.com/opentoonz/opentoonz_sample)）3本でも読み出しを確認していますが、ライセンスが非営利限定（CC BY-NC 4.0）のためリポジトリには入れていません。

## 正しさの確かめ方

形式ごとに何を根拠にし、何を確かめ、何を確かめていないかは [FORMATS.md](FORMATS.md) にまとめています。DiTiS との突き合わせは `node tools/check-ditis.mjs /path/to/ditis` で再現できます。

TDTS 側の基準は、東映デジタルタイムシートが保存したシートです。`tests/data/tabs_v10.tdts`（兼用カットとタブ）と `cuts_v10.tdts`（カットごとのカット番号）はアプリケーションが保存したファイルそのもので、`saved_v10.tdts` はこのクレートが書き出したファイルを**キー構成・キー順・インデント・改行まで、アプリケーションが保存した別のシートとバイト単位で突き合わせて確認**したものです（そのシート自体は入っていません）。どれも読んで書き戻すとバイト単位で一致します。出どころは NOTICE にあります。合成データの `synthetic_v7.tdts` は読み込みのテストにのみ使います——これを書き出しの基準にしていたために、このクレートは存在しないキー `showHeaderDummy` を書き続けていました。

XDTS には[公開スキーマ](https://github.com/shun-iwasawa/XDTS-uext)（[version 10 の原文 PDF](https://vd.clipstudio.net/clipcontent/paint/app/ToeiAnimation/XDTSFileFormat_ver10_en.pdf)）がありますが、**TDTS には仕様書がありません**。そこで `tests/data/` に**実際のアプリケーションが保存したシート**を置き、書き出した JSON の**キー構成が完全に一致する**ことを両方向で検証しています。

これが無かったために、別のプロジェクトでは `timeSheets` に `version: 5` を書いたファイルを数ヶ月にわたって出し続けていました。

変化点というモデル自体も実物で確かめています。CLIP STUDIO PAINT EX 5.1.5 で架空のキャンバスを作って書き出した XDTS（`tests/data/csp_5_1_5_*.xdts`）で、XDTS のコマ番号が0始まり（CSP の画面は1始まり）であること、セルを置いたコマ・空セル・中割ラベル・同じセルの指定し直しがそれぞれ変化点になることを確かめています（`tests/csp_5_1_5.rs`、手順と画面上の内容は `incoming/csp/README.md`）。

## 外から来たファイル

壊れたファイルや悪意のあるファイルを渡されても、プロセスを落とさずにエラーを返すことを目標にしています（`tests/robustness.rs`）。

- **長さの上限**：どの形式でも、`MAX_FRAMES`（100万コマ、24fps で11時間半）を超える長さやコマ番号は `Error::Parse` にします。仕様に上限はありませんが、数百バイトのファイルが40億コマを名乗れて、1コマずつ何かをする処理（OpenToonz のセルの並び、DiTiS の全コマの値）がそれを全部持とうとするためです
- DiTiS の読み込みは `frames` が名乗る長さではなく、ファイルが実際に持つ値の分だけ働きます
- TNZ のタグの入れ子は1024段まで（JSON は128段まで）。それを超えるとエラーです。以前の版は入れ子の深いシーンでスタックを使い果たして落ちていました
- 途中で切れたファイル、1バイトずつ壊した STS、順序の乱れた・重複した・負の変化点、オーバーフローするフレーム番号も、パニックせずに読むかエラーにすることをテストしています

## JSON について

JSON の読み書きはこのクレートの中にあり、外部のクレートには依存しません。そのかわり、**テストのときだけ** `serde_json` を検証用の相手として使います（`[dev-dependencies]` なので、このクレートを使う側では一切ビルドされません。`cargo tree -e normal` は依存ゼロのままです）。

`tests/json_oracle.rs` は、既知の罠の一覧と数千件の生成した入力について、両者が

1. 同じ文書を受け入れ、同じ文書を拒否すること
2. 受け入れた文書を、キーの順序まで同じ値として読むこと
3. このクレートが書き出したものを、`serde_json` が同じ値として読み戻すこと

を確かめています。パーサは RFC 8259 に厳密で、例外は先頭の BOM を読み飛ばすことと、入れ子を128段（`serde_json` と同じ）までに制限することの2つだけです。

このテストを入れる前のパーサには、`+1` や `01`、存在しないエスケープ、文字列中の生の制御文字を受け入れる、フォームフィードを空白とみなす、対になっていないサロゲートが後ろの文字を巻き込んで消す、`1e400` を無限大として読む、入れ子1,000段ほどのファイルでスタックを使い果たしてプロセスごと落ちる、小数を4桁に丸めて書く、といったバグがありました。古いパーサに対してこのテストを走らせると、そのほとんどを手書きの罠ではなくランダム生成の入力が自力で見つけます。

## CI

push のたびに GitHub Actions で次を確かめます（`.github/workflows/ci.yml`）。

- `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo doc`（警告をエラーとして）
- `cargo test` を **Linux と Windows** で。改行はこのクレートが正しくも間違ってもきた部分で、fixture がバイト単位のままテストに届くか（`.gitattributes` が効いているか）は Windows のチェックアウトでしか分かりません
- `Cargo.toml` の `rust-version`（1.85）でライブラリがビルドできること

外部の Action は `actions/checkout` だけで、Rust はランナーに入っている rustup で用意します。

## ライセンス

Apache-2.0。`tests/data/` のファイルの出どころ（CLIP STUDIO PAINT と東映デジタルタイムシートが架空の内容で書き出し・保存したファイル、DiTiS のコードが書いたファイル、[vdts-editor](https://github.com/lunafuse/vdts-editor) の合成データ、AE_RemapTria の STS、手で書いたシーンなど）とそれぞれのライセンスは NOTICE にあります。
