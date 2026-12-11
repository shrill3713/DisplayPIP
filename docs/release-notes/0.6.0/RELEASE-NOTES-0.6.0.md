<details lang="en" name="notes-languages" open>
<summary>English</summary>

# DisplayPIP 0.6.0

First full release, with a resizable display preview, Always on Top, Fit/Stretch, Pause/Play, fullscreen, and frameless controls.

## Compatibility

Windows 11, a Direct3D 11-capable GPU, and at least two displays visible in Windows Display Settings. Windows 10 has not been validated.

Choose **x64** for PCs with 64-bit Intel or AMD processors, or **ARM64** for Windows on Arm PCs.

## Windows downloads

- **x64:** [DisplayPIP-v0.6.0-x64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-x64.zip)
- **ARM64:** [DisplayPIP-v0.6.0-arm64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-arm64.zip)
- **Checksums:** [SHA256SUMS.txt](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/SHA256SUMS.txt)

GitHub's **Source code** archives are for building the app, not running it.

## Windows setup

1. Extract the entire matching ZIP to a writable folder, then run **DisplayPIP-x64.exe** or **DisplayPIP-arm64.exe**. No installer or Rust installation is required.
2. The Windows app is unsigned. If the blue **“Windows protected your PC”** screen appears for your trusted download, select **More info → Run anyway**, if available.

Confirmed on Intel x64. ARM64 has only been confirmed in a virtual machine.

<details>
<summary>Settings, removal, and download verification</summary>

Settings are saved in `%LOCALAPPDATA%\DisplayPIP\settings.ini`. To reset, close the app and delete that file. To remove the app, delete the extracted folder; optionally delete `%LOCALAPPDATA%\DisplayPIP` too. Settings are stored per user, outside the extracted folder.

To verify a download, run the command below and compare the result with the matching line in `SHA256SUMS.txt`. Substitute the ARM64 ZIP name if needed.

```powershell
Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256
```

</details>

</details>

<details lang="zh-Hans" name="notes-languages">
<summary>简体中文</summary>

# DisplayPIP 0.6.0

首个正式版本，提供可调整大小的显示器预览、始终置顶、适应窗口/拉伸、暂停/播放、全屏及无边框控制。

## 兼容性

需要 Windows 11、支持 Direct3D 11 的 GPU，以及 Windows 显示设置中可见的至少两台显示器。Windows 10 尚未验证。

配备 Intel 或 AMD 64 位处理器的电脑请选择 **x64**；Windows on Arm 电脑请选择 **ARM64**。

## Windows 下载

- **x64:** [DisplayPIP-v0.6.0-x64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-x64.zip)
- **ARM64:** [DisplayPIP-v0.6.0-arm64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-arm64.zip)
- **校验和：** [SHA256SUMS.txt](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/SHA256SUMS.txt)

GitHub 的 **Source code** 压缩包用于构建应用，不能直接运行。

## Windows 设置

1. 将对应 ZIP 完整解压到可写文件夹，然后运行 **DisplayPIP-x64.exe** 或 **DisplayPIP-arm64.exe**。无需安装程序或 Rust。
2. Windows 应用未签名。如果可信下载出现蓝色的 **“Windows 已保护你的电脑”** 提示，请在可用时选择 **更多信息 → 仍要运行**。

已在 Intel x64 上确认。ARM64 仅在虚拟机中确认。

<details>
<summary>设置、移除与下载验证</summary>

设置保存在 `%LOCALAPPDATA%\DisplayPIP\settings.ini`。重置时请关闭应用并删除该文件。移除应用时删除解压后的文件夹；也可删除 `%LOCALAPPDATA%\DisplayPIP`。设置按用户保存在解压文件夹之外。

运行以下命令，将结果与 `SHA256SUMS.txt` 中对应行比较。ARM64 请替换 ZIP 文件名。

```powershell
Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256
```

</details>

</details>

<details lang="ja" name="notes-languages">
<summary>日本語</summary>

# DisplayPIP 0.6.0

初の正式リリース。サイズ変更可能なディスプレイプレビュー、最前面表示、フィット/引き伸ばし、一時停止/再生、全画面、フレームレス操作に対応しています。

## 互換性

Windows 11、Direct3D 11 対応 GPU、および Windows のディスプレイ設定に表示される 2 台以上のディスプレイが必要です。Windows 10 は未検証です。

64 ビット Intel または AMD プロセッサ搭載 PC は **x64**、Windows on Arm PC は **ARM64** を選んでください。

## Windows ダウンロード

- **x64:** [DisplayPIP-v0.6.0-x64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-x64.zip)
- **ARM64:** [DisplayPIP-v0.6.0-arm64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-arm64.zip)
- **チェックサム：** [SHA256SUMS.txt](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/SHA256SUMS.txt)

GitHub の **Source code** アーカイブはビルド用で、そのまま実行できません。

## Windows セットアップ

1. 対応する ZIP 全体を書き込み可能なフォルダに展開し、**DisplayPIP-x64.exe** または **DisplayPIP-arm64.exe** を実行してください。インストーラーや Rust の導入は不要です。
2. Windows アプリは未署名です。信頼できるダウンロードで青い **「Windows によって PC が保護されました」** 画面が表示された場合、利用できれば **詳細情報 → 実行** を選んでください。

Intel x64 で動作確認済みです。ARM64 は仮想マシンでのみ確認済みです。

<details>
<summary>設定、削除、ダウンロードの検証</summary>

設定は `%LOCALAPPDATA%\DisplayPIP\settings.ini` に保存されます。リセットするにはアプリを閉じ、このファイルを削除します。アプリを削除するには展開したフォルダを削除し、必要に応じて `%LOCALAPPDATA%\DisplayPIP` も削除してください。設定は展開先とは別にユーザーごとに保存されます。

次のコマンドを実行し、結果を `SHA256SUMS.txt` の対応する行と比較してください。ARM64 の場合は ZIP 名を置き換えます。

```powershell
Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256
```

</details>

</details>

<details lang="ko" name="notes-languages">
<summary>한국어</summary>

# DisplayPIP 0.6.0

첫 정식 릴리스입니다. 크기 조절 가능한 디스플레이 미리 보기, 항상 위에 표시, 맞춤/늘이기, 일시 정지/재생, 전체 화면 및 테두리 없는 제어를 제공합니다.

## 호환성

Windows 11, Direct3D 11 지원 GPU, Windows 디스플레이 설정에 표시되는 디스플레이 두 대 이상이 필요합니다. Windows 10은 검증되지 않았습니다.

64비트 Intel 또는 AMD 프로세서 PC는 **x64**, Windows on Arm PC는 **ARM64**를 선택하세요.

## Windows 다운로드

- **x64:** [DisplayPIP-v0.6.0-x64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-x64.zip)
- **ARM64:** [DisplayPIP-v0.6.0-arm64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-arm64.zip)
- **체크섬:** [SHA256SUMS.txt](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/SHA256SUMS.txt)

GitHub의 **Source code** 압축 파일은 빌드용이며 바로 실행할 수 없습니다.

## Windows 설정

1. 해당 ZIP 전체를 쓰기 가능한 폴더에 압축 해제한 다음 **DisplayPIP-x64.exe** 또는 **DisplayPIP-arm64.exe**를 실행하세요. 설치 프로그램이나 Rust 설치는 필요 없습니다.
2. Windows 앱은 서명되지 않았습니다. 신뢰할 수 있는 다운로드에서 파란색 **“Windows의 PC 보호”** 화면이 나타나면 가능한 경우 **추가 정보 → 실행**을 선택하세요.

Intel x64에서 확인했습니다. ARM64는 가상 머신에서만 확인했습니다.

<details>
<summary>설정, 제거 및 다운로드 확인</summary>

설정은 `%LOCALAPPDATA%\DisplayPIP\settings.ini`에 저장됩니다. 초기화하려면 앱을 닫고 이 파일을 삭제하세요. 제거하려면 압축 해제한 폴더를 삭제하고 필요하면 `%LOCALAPPDATA%\DisplayPIP`도 삭제하세요. 설정은 압축 해제한 폴더 외부에 사용자별로 저장됩니다.

다음 명령을 실행하고 결과를 `SHA256SUMS.txt`의 해당 줄과 비교하세요. ARM64의 경우 ZIP 이름을 바꾸세요.

```powershell
Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256
```

</details>

</details>

<details lang="ru" name="notes-languages">
<summary>Русский</summary>

# DisplayPIP 0.6.0

Первый полноценный выпуск: предпросмотр дисплея с изменяемым размером, режим поверх всех окон, вписывание/растягивание, пауза/воспроизведение, полный экран и режим без рамки.

## Совместимость

Нужны Windows 11, GPU с поддержкой Direct3D 11 и как минимум два дисплея, видимых в параметрах экрана Windows. Windows 10 не проверена.

Для ПК с 64-битным процессором Intel или AMD выберите **x64**, для ПК с Windows on Arm — **ARM64**.

## Загрузки для Windows

- **x64:** [DisplayPIP-v0.6.0-x64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-x64.zip)
- **ARM64:** [DisplayPIP-v0.6.0-arm64.zip](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/DisplayPIP-v0.6.0-arm64.zip)
- **Контрольные суммы:** [SHA256SUMS.txt](https://github.com/shrill3713/DisplayPIP/releases/download/v0.6.0/SHA256SUMS.txt)

Архивы GitHub **Source code** предназначены для сборки приложения, а не для запуска.

## Запуск в Windows

1. Полностью распакуйте подходящий ZIP в папку с правом записи и запустите **DisplayPIP-x64.exe** или **DisplayPIP-arm64.exe**. Установщик и установка Rust не нужны.
2. Приложение Windows не подписано. Если для доверенной загрузки появляется синий экран **«Система Windows защитила ваш компьютер»**, выберите **Подробнее → Выполнить в любом случае**, если доступно.

Работа подтверждена на Intel x64. ARM64 подтверждён только в виртуальной машине.

<details>
<summary>Настройки, удаление и проверка загрузки</summary>

Настройки сохраняются в `%LOCALAPPDATA%\DisplayPIP\settings.ini`. Для сброса закройте приложение и удалите этот файл. Для удаления приложения удалите распакованную папку и при желании `%LOCALAPPDATA%\DisplayPIP`. Настройки хранятся отдельно для каждого пользователя, вне распакованной папки.

Выполните следующую команду и сравните результат с соответствующей строкой в `SHA256SUMS.txt`. Для ARM64 замените имя ZIP.

```powershell
Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256
```

</details>

</details>
