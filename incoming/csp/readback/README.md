# CSP は version 10 の XDTS を読めるか

CLIP STUDIO PAINT EX 5.1.5 は、カメラ位置の入った XDTS を `"version": 5` で書き出します（`tests/data/csp_5_1_5_camera*.xdts`）。仕様書（2022-12-06）は `version` に 10 を許していますが、カメラ値と version 10 を結びつける規則は書いていません。このクレートは CSP と同じく常に 5 で書いています。10 で書いても CSP が読めるかを確かめるためのファイルです。

## ファイル

`../xdts_sample_camera.xdts` と `../xdts_sample_camera2.xdts`（CSP 5.1.5 自身の書き出し）の `"version":5,` の行を `"version":10,` に変えただけのもの。ほかのバイトは同じです。

- `xdts_sample_camera_v10.xdts`：カメラ欄は範囲ラベル「PAN」（12–17 コマ目）
- `xdts_sample_camera2_v10.xdts`：カメラ欄は範囲ラベル「FIX」（0–11 コマ目）と「PAN」（12–17 コマ目）、その全コマに補間した値

## 手順（CLIP STUDIO PAINT EX 5.1.5）

1. 新規のアニメーションキャンバスを作る（24fps、24 コマ）
2. [ファイル]→[読み込み]→[タイムシート情報] で `xdts_sample_camera2_v10.xdts` を読み込む
3. 比較のため、別の新規キャンバスで元の `../xdts_sample_camera2.xdts`（version 5）も同じように読み込む
4. `xdts_sample_camera_v10.xdts` でも同じことをする

## 見ること

- 読み込めるか、エラーや警告が出るか（出たら文言をそのまま）
- セルの並びが version 5 のものと同じか
- 2D カメラフォルダーができるか。位置・拡大率・回転とトラックラベル（PAN / FIX）が version 5 のものと同じか
- できれば、読み込んだキャンバスからもう一度「タイムシート情報」を書き出したとき、`version` がいくつになるか
