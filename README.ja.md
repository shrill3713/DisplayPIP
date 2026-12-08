# DisplayPIP v0.6.0 プレビュー

[English](README.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md)

<img src="assets/icon.png" alt="DisplayPIP" width="128">

別のディスプレイをサイズ変更可能な閲覧専用ウィンドウに表示する、軽量な Windows アプリです。DisplayPIP 初のプレビューリリースで、一部の検証は未完了です。

## 動作環境とダウンロード

Windows 11、Direct3D 11 対応 GPU、および Windows のディスプレイ設定に表示される 2 台以上のディスプレイが必要です。Windows 10 は本リリースでは未検証です。Intel/AMD PC は **x64**、Windows on Arm は **ARM64** を選んでください。実行に Rust は不要です。

## 使い方と操作

1. [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases) から対応する ZIP をダウンロードしてすべて展開し、`DisplayPIP-x64.exe` または `DisplayPIP-arm64.exe` を実行します。インストーラーは不要です。
2. 初回起動時、2 台の場合はメイン以外のディスプレイを選択します。3 台以上の場合は「ディスプレイ」メニューでソースを選択してください。1 台の場合はもう 1 台接続してください。
3. 「表示」メニューで最前面表示、フィット/引き伸ばし、最大化/元に戻す、全画面、フレームレスを設定します。フィットは縦横比を維持して黒帯を表示し、引き伸ばしはウィンドウ全体を埋めます。
4. 「一時停止/再生」で最後の表示フレームを保持、または再開します。最小化中はライブキャプチャを停止し、復元時に再開します。ただし手動の一時停止は維持します。
5. **F11** で全画面を切り替え、**Esc** で解除します。フレームレスでは左ドラッグで移動、端のドラッグでサイズ変更、映像や黒帯の右クリックですべての操作とウィンドウ枠の復元が可能です。
6. 「言語」から English、简体中文、繁體中文、日本語、한국어、Русский を選べます。変更は即時反映され、保存されます。

## 動作・制限・検証状況

- プレビューをソース画面に重ねないでください。再帰表示を防ぐため、重なるとキャプチャを停止します。ソース切断時もウィンドウは開いたままで、同じソースの再接続時に再開します。手動の一時停止は「再生」まで維持されます。
- プレビューから元の画面を操作することはできません。保護されたコンテンツや排他的全画面アプリは黒く表示される場合があります。ウィンドウ表示やボーダーレス表示を試してください。
- アプリの描画上限は 30 fps です。Windows のキャプチャ API はそれ以上の頻度でフレームを渡す場合があります。遅延、FPS、CPU、GPU、メモリ使用量の保証はありません。
- 以前のビルドでは Windows ARM64 および Intel x64 のネイティブ環境でライブ表示とタスクバーからの復元を確認済みです。v0.6.0 の両パッケージはビルド、アーキテクチャ、バージョン、埋め込みアイコン、アーカイブの確認を通過しました。Windows 11 ARM64 で両実行ファイルのウィンドウが応答することを確認しました（x64 はエミュレーション）。保存済みソースが未接続のため、新ビルドのライブキャプチャは未検証です。記録は [RELEASE-CHECKLIST.md](RELEASE-CHECKLIST.md) を参照してください。
- プレビューを置いた画面の取り外し後の復元、混在 DPI/縦向き画面、一時停止中のサイズ変更・再接続、表示モード変更後の保存位置、直接的なフレームレート測定は未検証です。

## 設定と削除

ソース、通常ウィンドウの位置とサイズ、拡大縮小、最前面表示、言語は `%LOCALAPPDATA%\DisplayPIP\settings.ini` に保存します。初期化するにはアプリを終了してこのファイルを削除してください。アプリを削除するには展開したフォルダーを削除し、必要に応じて `%LOCALAPPDATA%\DisplayPIP` も削除します。「ポータブル」はインストーラー不要という意味で、設定はユーザーごとに保存されます。

## 謝辞とライセンス

DisplayPIP は [Ryu2O77 氏の ScreenMirror v0.5.0](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0) を基にしています。基点コミットは `5f6c1d3105ca5d0dd3c1888a467452903f98c120` です。Windows Graphics Capture / Direct3D 11 の元の実装に感謝します。元の MIT 著作権表示とライセンスは [LICENSE](LICENSE) にそのまま保持しています。Rust、windows-rs、winresource、および間接依存の貢献者にも感謝します。正確なバージョンと原文は [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) にあります。本リリースでは上流のアイコンを DisplayPIP の新しい透明な重なり合う画面のアイコンに置き換えています。翻訳による説明はライセンス原文に代わるものではありません。

## トラブル対処と報告

映像が黒い、または止まる場合は、ソース選択、一時停止、画面の重なり、タイトルや右クリックメニューの状態・エラーコードを確認してください。[Issues](https://github.com/shrill3713/DisplayPIP/issues) への報告にはアプリと Windows のバージョン、CPU アーキテクチャ、画面配置と拡大率、再現手順、エラーコードを含めてください。個人情報を含む画面は投稿しないでください。

## ソースからのビルド

MSVC 版 Rust と、Windows SDK および ARM64/x64 対応を含む Visual Studio C++ ビルドツールをインストールします。対応する Visual Studio 開発者シェルで実行してください。

```powershell
.\tools\build-windows.ps1
# ARM64 only / x64 only:
.\tools\build-windows.ps1 -Architecture arm64
.\tools\build-windows.ps1 -Architecture x64
```

`dist\windows\DisplayPIP-v0.6.0-arm64.zip` · `dist\windows\DisplayPIP-v0.6.0-x64.zip` · `dist\windows\SHA256SUMS.txt`

## ダウンロードの検証

`Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256` を実行し（ARM64 の場合はファイル名を変更）、`SHA256SUMS.txt` の該当行と比較してください。
