# 結果：CSP 5.1.5 は version 10 の XDTS を読めるか

確認日：2026-12-01 / CLIP STUDIO PAINT EX 5.1.5（macOS）/ computer use で操作

## 結論

**読める。version 10 と version 5 で、CSP の読み込み結果に違いは見つからなかった。**

- 読み込み時にエラーも警告も出なかった（ダイアログは出ず、そのままキャンバスに反映）
- version 10 を読んだキャンバスと version 5 を読んだキャンバスから書き出し直した XDTS は、2 つのサンプルどちらでもバイト単位で同じ（`diff` の差分なし）
- 書き出し直したファイルの `version` は **5**（読み込んだファイルが 10 でも、CSP は 5 で書く）

このことから、xdts クレートが `"version": 10` を書いても、CSP 5.1.5 での読み込みでは問題にならないと判断できる。

## 手順

新規アニメーションキャンバス（320×240px、24fps、24 コマ、作品の用途「アニメーション」の初期値）を 4 つ作り、それぞれで
[ファイル]→[読み込み]→[タイムシート情報] を 1 回だけ実行した。

| キャンバス | 読み込んだファイル |
|---|---|
| 1 | `readback/xdts_sample_camera2_v10.xdts`（version 10） |
| 2 | `xdts_sample_camera2.xdts`（version 5） |
| 3 | `readback/xdts_sample_camera_v10.xdts`（version 10） |
| 4 | `xdts_sample_camera.xdts`（version 5） |

各キャンバスから [ファイル]→[アニメーション書き出し]→[タイムシート情報] で書き出し直した（書き出し時に追加のダイアログは出なかった）。
作業用キャンバスは保存していない。

## 見たこと

### エラー・警告

4 回とも、エラーや警告のダイアログは出なかった。ファイル選択後すぐにレイヤーとタイムラインが更新された。

### セルの並び

画面上：4 つのキャンバスとも、レイヤーは「カメラ 1」「フォルダー 1 : 0」「アニメーションフォルダー : 1」（中にセル 1）＋用紙で同じ。
タイムラインの「フォルダー 1」は 7 コマ目から始まる区間表示で、version 10 / 5 で同じ見た目。

書き出し直したファイル：アニメーションフォルダー・フォルダー 1（`fieldId` 0）の内容は、元ファイルと完全に一致（4 ファイルとも）。

- アニメーションフォルダー：0:`1` 6:`2` 8:`SYMBOL_TICK_1` 12:`SYMBOL_NULL_CELL` 14:`1` 16:`1` 18:`3` 20:`SYMBOL_TICK_2` 24:`SYMBOL_NULL_CELL`
- フォルダー 1：0:`SYMBOL_NULL_CELL` 6:`1` 12:`2` 24:`SYMBOL_NULL_CELL`

### 2D カメラフォルダー

4 つとも「カメラ 1」（2D カメラフォルダー）ができた。

| | camera2（v10） | camera2（v5） | camera（v10） | camera（v5） |
|---|---|---|---|---|
| トラックラベル（タイムライン表示） | FIX 1–12 コマ目、PAN 13–18 コマ目 | 同左 | PAN 13–18 コマ目 | 同左 |
| キーフレーム（タイムライン上の点） | 1・13・19 コマ目付近 | 同左 | 確認していない | 確認していない |
| ツールプロパティの位置 / 拡大率 / 回転角 / 回転中心（1 コマ目） | X 232.0, Y 174.0 / 100.0 / 0.0 / 160.0, 120.0 | 同左 | 同左 | 同左 |

（タイムラインのコマ番号は 1 始まり。XDTS の `frame` 0–11 が 1–12 コマ目にあたる）

**注意：CSP 5.1.5 は XDTS のカメラ値（位置・拡大率・回転）を読み込みに使っていない。** これは version 10 でも 5 でも同じ。

- 書き出し直したファイルのカメラ欄は、どのコマも `232.0, 174.0, 100.0, 0.0, 160.0, 120.0` になる。これは余白込みのキャンバス（464×348）の中心で、新規カメラの初期値
- 元ファイルの補間値（例：camera2 の 1 コマ目 `232.6, 174.0, 100.4, 0.3`、PAN の `260.0, 174.0, 120.0, 15.0`）は読み込みで失われる
- トラックラベル（FIX / PAN / `SYMBOL_HYPHEN`）と、カメラ欄が出るコマの範囲（camera2 は 0–17、camera は 12–17）は保たれる

つまり「カメラ値が version 5 を読んだときと同じか」は「同じ（どちらも捨てられる）」。

## 書き出し直したファイル

- `readback_camera2_v10_reexport.xdts`：手順 4 の成果物（camera2 v10 を読んで書き出し直し）
- 比較用に、同じ操作でできた `readback_camera2_v5_reexport.xdts`・`readback_camera_v10_reexport.xdts`・`readback_camera_v5_reexport.xdts` も置いた

```
$ grep '"version"' readback_*.xdts
readback_camera2_v10_reexport.xdts:"version":5,
readback_camera2_v5_reexport.xdts:"version":5,
readback_camera_v10_reexport.xdts:"version":5,
readback_camera_v5_reexport.xdts:"version":5,

$ cmp readback_camera2_v10_reexport.xdts readback_camera2_v5_reexport.xdts   # 差分なし
$ cmp readback_camera_v10_reexport.xdts  readback_camera_v5_reexport.xdts    # 差分なし
```

### `diff ../xdts_sample_camera2.xdts readback_camera2_v10_reexport.xdts`

違いはカメラ欄の値だけ（1–17 フレームの X・拡大率・回転が初期値に戻る）。`version` 行（5）、ヘッダー、セル、トラックラベルは同じ。0 フレームはもともと初期値と同じなので差分に出ない。

```
193c193
< "232.6",
---
> "232.0",
195,196c195,196
< "100.4",
< "0.3",
---
> "100.0",
> "0.0",
210c210
< "234.1",
---
> "232.0",
212,213c212,213
< "101.5",
< "1.1",
---
> "100.0",
> "0.0",
（以下、frame 3–17 で同じ形の差分が続く。frame 12–17 は "260.0"/"120.0"/"15.0" → "232.0"/"100.0"/"0.0"）
```

ファイルサイズ：元 3451 バイト → 書き出し直し 3441 バイト（`15.0`→`0.0` などで桁が減る分）。

## ついでに気づいたこと

- `README.md` は `xdts_sample_camera2_v10.xdts` を「範囲ラベル FIX（0–17 コマ目）」と書いているが、ファイルの中身は FIX が frame 0–11、PAN が frame 12–17。CSP の表示もそうなっている
