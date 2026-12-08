#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Language {
    #[default]
    English,
    SimplifiedChinese,
    TraditionalChinese,
    Japanese,
    Korean,
    Russian,
}

impl Language {
    pub const ALL: [Self; 6] = [
        Self::English,
        Self::SimplifiedChinese,
        Self::TraditionalChinese,
        Self::Japanese,
        Self::Korean,
        Self::Russian,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::SimplifiedChinese => "zh-Hans",
            Self::TraditionalChinese => "zh-Hant",
            Self::Japanese => "ja",
            Self::Korean => "ko",
            Self::Russian => "ru",
        }
    }

    pub fn from_code(code: &str) -> Self {
        Self::ALL.into_iter().find(|language| language.code() == code).unwrap_or_default()
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::SimplifiedChinese => "简体中文",
            Self::TraditionalChinese => "繁體中文",
            Self::Japanese => "日本語",
            Self::Korean => "한국어",
            Self::Russian => "Русский",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Self::English => &ENGLISH,
            Self::SimplifiedChinese => &SIMPLIFIED_CHINESE,
            Self::TraditionalChinese => &TRADITIONAL_CHINESE,
            Self::Japanese => &JAPANESE,
            Self::Korean => &KOREAN,
            Self::Russian => &RUSSIAN,
        }
    }
}

pub struct Strings {
    pub display: &'static str,
    pub view: &'static str,
    pub language: &'static str,
    pub maximize_restore: &'static str,
    pub full_screen: &'static str,
    pub frameless: &'static str,
    pub show_frame: &'static str,
    pub minimize: &'static str,
    pub close: &'static str,
    pub top_on: &'static str,
    pub top_off: &'static str,
    pub fit: &'static str,
    pub stretch: &'static str,
    pub play: &'static str,
    pub pause: &'static str,
    pub paused: &'static str,
    pub disconnected: &'static str,
    pub connect_display: &'static str,
    pub select_display: &'static str,
    pub move_preview: &'static str,
    pub capture_failed: &'static str,
    pub frame_error: &'static str,
    pub unnamed_monitor: &'static str,
    pub primary: &'static str,
}

const ENGLISH: Strings = Strings {
    display: "&Display",
    view: "&View",
    language: "&Language",
    maximize_restore: "Ma&ximize / Restore",
    full_screen: "&Full Screen",
    frameless: "Frame&less",
    show_frame: "Show Window &Frame",
    minimize: "Mi&nimize",
    close: "&Close",
    top_on: "Always on &Top: On",
    top_off: "Always on &Top: Off",
    fit: "&Scale: Fit",
    stretch: "&Scale: Stretch",
    play: "&Play",
    pause: "&Pause",
    paused: "Paused",
    disconnected: "Source display disconnected",
    connect_display: "Connect another display",
    select_display: "Select a source display",
    move_preview: "Move preview off source display",
    capture_failed: "Capture failed",
    frame_error: "Frame error",
    unnamed_monitor: "Unnamed monitor",
    primary: "primary",
};

const SIMPLIFIED_CHINESE: Strings = Strings {
    display: "显示器",
    view: "视图",
    language: "语言",
    maximize_restore: "最大化 / 还原",
    full_screen: "全屏",
    frameless: "无边框模式",
    show_frame: "显示窗口边框",
    minimize: "最小化",
    close: "关闭",
    top_on: "始终置顶：开启",
    top_off: "始终置顶：关闭",
    fit: "缩放：适应窗口",
    stretch: "缩放：拉伸",
    play: "播放",
    pause: "暂停",
    paused: "已暂停",
    disconnected: "源显示器已断开连接",
    connect_display: "请连接另一台显示器",
    select_display: "请选择源显示器",
    move_preview: "请将预览窗口移出源显示器",
    capture_failed: "捕获失败",
    frame_error: "帧显示错误",
    unnamed_monitor: "未命名显示器",
    primary: "主显示器",
};

const TRADITIONAL_CHINESE: Strings = Strings {
    display: "顯示器",
    view: "檢視",
    language: "語言",
    maximize_restore: "最大化 / 還原",
    full_screen: "全螢幕",
    frameless: "無邊框模式",
    show_frame: "顯示視窗邊框",
    minimize: "最小化",
    close: "關閉",
    top_on: "永遠置頂：開啟",
    top_off: "永遠置頂：關閉",
    fit: "縮放：適合視窗",
    stretch: "縮放：拉伸",
    play: "播放",
    pause: "暫停",
    paused: "已暫停",
    disconnected: "來源顯示器已中斷連線",
    connect_display: "請連接另一部顯示器",
    select_display: "請選擇來源顯示器",
    move_preview: "請將預覽視窗移出來源顯示器",
    capture_failed: "擷取失敗",
    frame_error: "畫面顯示錯誤",
    unnamed_monitor: "未命名顯示器",
    primary: "主要顯示器",
};

const JAPANESE: Strings = Strings {
    display: "ディスプレイ",
    view: "表示",
    language: "言語",
    maximize_restore: "最大化 / 元に戻す",
    full_screen: "全画面表示",
    frameless: "枠なし表示",
    show_frame: "ウィンドウ枠を表示",
    minimize: "最小化",
    close: "閉じる",
    top_on: "常に手前に表示：オン",
    top_off: "常に手前に表示：オフ",
    fit: "拡大縮小：ウィンドウに合わせる",
    stretch: "拡大縮小：引き伸ばす",
    play: "再生",
    pause: "一時停止",
    paused: "一時停止中",
    disconnected: "表示元のディスプレイが切断されました",
    connect_display: "別のディスプレイを接続してください",
    select_display: "表示元のディスプレイを選択してください",
    move_preview: "プレビューを表示元とは別のディスプレイに移動してください",
    capture_failed: "キャプチャに失敗しました",
    frame_error: "フレームの表示エラー",
    unnamed_monitor: "名前のないディスプレイ",
    primary: "メイン",
};

const KOREAN: Strings = Strings {
    display: "디스플레이",
    view: "보기",
    language: "언어",
    maximize_restore: "최대화 / 복원",
    full_screen: "전체 화면",
    frameless: "테두리 없는 모드",
    show_frame: "창 테두리 표시",
    minimize: "최소화",
    close: "닫기",
    top_on: "항상 위에 표시: 켜짐",
    top_off: "항상 위에 표시: 꺼짐",
    fit: "크기 조정: 창에 맞추기",
    stretch: "크기 조정: 늘이기",
    play: "재생",
    pause: "일시 정지",
    paused: "일시 정지됨",
    disconnected: "원본 디스플레이 연결이 끊어졌습니다",
    connect_display: "디스플레이를 하나 더 연결하세요",
    select_display: "원본 디스플레이를 선택하세요",
    move_preview: "미리 보기 창을 원본이 아닌 디스플레이로 옮기세요",
    capture_failed: "캡처 실패",
    frame_error: "프레임 표시 오류",
    unnamed_monitor: "이름 없는 디스플레이",
    primary: "주 디스플레이",
};

const RUSSIAN: Strings = Strings {
    display: "Дисплей",
    view: "Вид",
    language: "Язык",
    maximize_restore: "Развернуть / Восстановить",
    full_screen: "Полноэкранный режим",
    frameless: "Режим без рамки",
    show_frame: "Показать рамку окна",
    minimize: "Свернуть",
    close: "Закрыть",
    top_on: "Поверх всех окон: вкл.",
    top_off: "Поверх всех окон: выкл.",
    fit: "Масштаб: по размеру окна",
    stretch: "Масштаб: растянуть",
    play: "Воспроизвести",
    pause: "Пауза",
    paused: "На паузе",
    disconnected: "Исходный дисплей отключён",
    connect_display: "Подключите ещё один дисплей",
    select_display: "Выберите исходный дисплей",
    move_preview: "Переместите окно предпросмотра на другой дисплей",
    capture_failed: "Не удалось начать захват",
    frame_error: "Ошибка отображения кадра",
    unnamed_monitor: "Дисплей без имени",
    primary: "основной",
};
