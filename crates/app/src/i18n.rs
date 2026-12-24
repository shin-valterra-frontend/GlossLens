//! The words of the app itself in twelve languages. Vietnamese comes first and is what the code is written in; a line here gives the others.
//! What is translated and read out stays Vietnamese: this is only about buttons and messages.

/// Key for the settings file, and the name in the language itself.
pub const LANGS: [(&str, &str); 12] = [("vi", "Tiếng Việt"), ("en", "English"), ("zh", "中文"), ("hi", "हिन्दी"), ("es", "Español"), ("ar", "العربية"), ("fr", "Français"), ("pt", "Português"), ("ru", "Русский"), ("ja", "日本語"), ("ko", "한국어"), ("de", "Deutsch")];
/// Vietnamese, English, Chinese, Hindi, Spanish, Arabic, French, Portuguese, Russian, Japanese, Korean, German.
type Line = [&'static str; 12];
const TEXT: &[Line] = &[
    ["Đang nghe", "Listening", "聆听中", "सुन रहे हैं", "Escuchando", "استماع", "Écoute", "Ouvindo", "Слушаю", "聞き取り中", "듣는 중", "Hört zu"],
    ["Đang đọc", "Reading", "阅读中", "पढ़ रहे हैं", "Leyendo", "قراءة", "Lecture", "Lendo", "Чтение", "読み取り中", "읽는 중", "Liest vor"],
    ["Bật dịch", "Start", "开始翻译", "अनुवाद चालू", "Traducir", "بدء الترجمة", "Traduire", "Traduzir", "Включить", "翻訳を開始", "번역 시작", "Übersetzung an"],
    ["Tắt dịch", "Stop", "停止翻译", "अनुवाद बंद", "Detener", "إيقاف الترجمة", "Arrêter", "Parar", "Выключить", "翻訳を停止", "번역 중지", "Übersetzung aus"],
    ["Đè dịch", "Translation", "译文", "अनुवाद", "Traducción", "الترجمة", "Traduction", "Tradução", "Перевод", "訳文", "번역문", "Übersetzung"],
    ["Song ngữ", "Both", "双语", "दोनों भाषाएँ", "Bilingüe", "ثنائي اللغة", "Bilingue", "Bilíngue", "Оба языка", "対訳", "이중 언어", "Zweisprachig"],
    ["Gốc", "Original", "原文", "मूल पाठ", "Original", "الأصل", "Original", "Original", "Оригинал", "原文", "원문", "Original"],
    ["Máy tính", "Computer", "电脑", "कंप्यूटर", "Ordenador", "الحاسوب", "Ordinateur", "Computador", "Компьютер", "パソコン", "컴퓨터", "Computer"],
    ["Micro", "Microphone", "麦克风", "माइक", "Micrófono", "الميكروفون", "Micro", "Microfone", "Микрофон", "マイク", "마이크", "Mikrofon"],
    ["Tạm dừng", "Pause", "暂停", "रोकें", "Pausar", "إيقاف مؤقت", "Pause", "Pausar", "Пауза", "一時停止", "일시정지", "Pause"],
    ["Quét tiếp", "Resume", "继续", "जारी रखें", "Reanudar", "متابعة", "Reprendre", "Continuar", "Продолжить", "再開", "계속", "Weiter"],
    ["Tùy chọn", "Options", "选项", "विकल्प", "Opciones", "خيارات", "Options", "Opções", "Настройки", "設定", "설정", "Optionen"],
    ["Đóng bảng", "Close", "关闭面板", "बंद करें", "Cerrar", "إغلاق", "Fermer", "Fechar", "Закрыть", "閉じる", "닫기", "Schließen"],
    ["Ẩn nút", "Hide", "隐藏", "छिपाएँ", "Ocultar", "إخفاء", "Masquer", "Ocultar", "Скрыть", "隠す", "숨기기", "Ausblenden"],
    ["Đọc", "Read out", "朗读", "सुनाएँ", "Leer", "اقرأ", "Lire", "Ler", "Вслух", "読む", "읽기", "Vorlesen"],
    ["Dừng đọc", "Stop", "停止", "रोकें", "Parar", "توقف", "Stop", "Parar", "Стоп", "停止", "중지", "Stopp"],
    ["Trọn đoạn", "Full text", "整段", "पूरा पैरा", "Párrafos", "فقرات كاملة", "Entiers", "Parágrafos", "Абзацы", "段落全体", "전체 단락", "Ganze Absätze"],
    ["Bỏ menu", "No menus", "略过菜单", "मेनू छोड़ें", "Sin menús", "بلا قوائم", "Sans menus", "Sem menus", "Без меню", "メニュー除外", "메뉴 제외", "Ohne Menüs"],
    ["Nhấn từ", "Emphasis", "重点", "मुख्य शब्द", "Énfasis", "إبراز", "Accent", "Ênfase", "Акценты", "強調", "강조", "Hervorheben"],
    ["đoạn", "blocks", "段", "अंश", "bloques", "فقرات", "blocs", "blocos", "блоков", "段落", "단락", "Absätze"],
    ["tạm dừng", "paused", "已暂停", "रुका हुआ", "en pausa", "متوقف", "en pause", "em pausa", "пауза", "一時停止", "일시정지", "pausiert"],
    ["Phụ đề sẽ hiện ở đây", "Subtitles will appear here", "字幕将显示在这里", "उपशीर्षक यहाँ दिखेंगे", "Los subtítulos aparecerán aquí", "ستظهر الترجمة هنا", "Les sous-titres apparaîtront ici", "As legendas aparecerão aqui", "Субтитры появятся здесь", "字幕はここに表示されます", "자막이 여기에 표시됩니다", "Untertitel erscheinen hier"],
    ["Đậm và đổi màu", "Bold colour", "加粗变色", "गाढ़ा और रंगीन", "Negrita y color", "عريض وملوّن", "Gras coloré", "Negrito e cor", "Жирный цвет", "太字と色", "굵게+색상", "Fett und farbig"],
    ["Tô bút dạ", "Highlighter", "荧光笔", "हाइलाइटर", "Marcador", "قلم تمييز", "Surligneur", "Marca-texto", "Маркер", "蛍光ペン", "형광펜", "Markierstift"],
    ["Không nhấn", "Plain", "不强调", "सादा", "Sin énfasis", "بلا إبراز", "Sans accent", "Sem ênfase", "Без акцентов", "強調なし", "강조 없음", "Ohne Hervorhebung"],
    ["Đèn rọi", "Spot light", "聚光灯", "स्पॉट लाइट", "Foco de luz", "ضوء مركّز", "Coup de projecteur", "Foco de luz", "Луч света", "スポットライト", "스포트라이트", "Scheinwerfer"],
    ["Chuyển sắc", "Gradient", "渐变色", "रंग ढाल", "Degradado", "تدرّج لوني", "Dégradé", "Gradiente", "Градиент", "グラデーション", "그라데이션", "Farbverlauf"],
    ["Phát sáng", "Glow", "发光", "चमक", "Brillo", "توهّج", "Lueur", "Brilho", "Свечение", "発光", "빛남", "Leuchten"],
    ["Đọc lướt", "Speed reading", "速读", "तेज़ पढ़ना", "Lectura rápida", "قراءة سريعة", "Lecture rapide", "Leitura rápida", "Быстрое чтение", "速読", "속독", "Schnelllesen"],
    ["Theo chuột", "Follow mouse", "跟随鼠标", "माउस के साथ", "Seguir ratón", "تتبّع المؤشر", "Suivre souris", "Seguir mouse", "За мышью", "マウス追従", "마우스 따라", "Der Maus folgen"],
    ["Dải ý chính", "Key points", "要点栏", "मुख्य बिंदु", "Ideas clave", "النقاط الرئيسية", "Points clés", "Pontos-chave", "Главное", "要点バー", "핵심 요약", "Kernpunkte"],
    ["Số", "123", "数字", "अंक", "123", "أرقام", "123", "123", "123", "数字", "숫자", "123"],
    ["Tên", "Names", "名称", "नाम", "Nombres", "أسماء", "Noms", "Nomes", "Имена", "名前", "이름", "Namen"],
    ["Ý", "Ideas", "要点", "विचार", "Ideas", "أفكار", "Idées", "Ideias", "Идеи", "要点", "요점", "Ideen"],
    ["Ý chính", "Key points", "要点", "मुख्य बिंदु", "Claves", "النقاط", "Points clés", "Pontos", "Главное", "要点", "핵심", "Kernpunkte"],
    ["Xoay núm để chỉnh, lăn chuột để chỉnh từng chút", "Turn a knob, or use the wheel for small steps", "转动旋钮调节，滚轮可微调", "नॉब घुमाएँ, या बारीक बदलाव के लिए व्हील चलाएँ", "Gira el mando o usa la rueda para ajustes finos", "أدر المقبض، أو استخدم العجلة للضبط الدقيق", "Tournez le bouton, ou la molette pour affiner", "Gire o botão ou use a roda para ajustes finos", "Крутите ручку, колесом мыши — точнее", "つまみを回す。ホイールで微調整", "노브를 돌리거나 휠로 미세 조정", "Knopf drehen zum Einstellen, Mausrad für feine Schritte"],
    ["Âm lượng giọng", "Voice volume", "语音音量", "आवाज़ की मात्रा", "Volumen de voz", "مستوى الصوت", "Volume de la voix", "Volume da voz", "Громкость голоса", "音声の音量", "음성 음량", "Stimmlautstärke"],
    ["Người nói", "Speaker", "说话人", "वक्ता", "Hablante", "المتحدث", "Locuteur", "Falante", "Говорящий", "話者", "화자", "Sprecher"],
    ["Giọng của tôi", "My voice", "我的声音", "मेरी आवाज़", "Mi voz", "صوتي", "Ma voix", "Minha voz", "Мой голос", "私の声", "내 목소리", "Meine Stimme"],
    ["giọng bạn", "your voice", "你的声音", "आपकी आवाज़", "tu voz", "صوتك", "ta voix", "sua voz", "твой голос", "あなたの声", "당신의 목소리", "deine Stimme"],
    ["1 giọng", "1 voice", "1 个语音", "1 आवाज़", "1 voz", "صوت واحد", "1 voix", "1 voz", "1 голос", "1つの音声", "음성 1개", "1 Stimme"],
    ["Chưa có giọng", "No voice", "暂无语音", "कोई आवाज़ नहीं", "Sin voz", "لا يوجد صوت", "Pas de voix", "Sem voz", "Нет голоса", "音声なし", "음성 없음", "Keine Stimme"],
    ["Tiếng gốc khi đọc", "Original sound", "朗读时的原声", "मूल आवाज़", "Sonido original", "الصوت الأصلي", "Son original", "Som original", "Исходный звук", "読み上げ中の原音", "낭독 중 원음", "Originalton beim Vorlesen"],
    ["Nền phụ đề", "Subtitle background", "字幕背景", "उपशीर्षक पृष्ठभूमि", "Fondo de subtítulos", "خلفية الترجمة", "Fond des sous-titres", "Fundo da legenda", "Фон субтитров", "字幕の背景", "자막 배경", "Untertitel-Hintergrund"],
    ["Nền kính", "Glass background", "玻璃背景", "काँच की पृष्ठभूमि", "Fondo del cristal", "خلفية الزجاج", "Fond du verre", "Fundo do vidro", "Фон стекла", "ガラスの背景", "유리 배경", "Glashintergrund"],
    ["Tắt", "Off", "关", "बंद", "No", "إيقاف", "Non", "Não", "Выкл", "オフ", "끔", "Aus"],
    ["độ to", "volume", "音量", "आवाज़", "volumen", "مستوى الصوت", "volume", "volume", "громкость", "音量", "음량", "Lautstärke"],
    ["tiếng gốc", "original", "原声", "मूल", "original", "الأصل", "original", "original", "исходный", "原音", "원음", "Originalton"],
    ["còn lại", "remains", "保留", "शेष", "restante", "المتبقي", "restant", "restante", "остаётся", "残り", "남음", "übrig"],
    ["Đặt lại", "Reset", "重置", "रीसेट", "Restablecer", "إعادة ضبط", "Réinitialiser", "Redefinir", "Сброс", "リセット", "초기화", "Zurücksetzen"],
    ["Tự động", "Automatic", "自动", "स्वचालित", "Automático", "تلقائي", "Automatique", "Automático", "Авто", "自動", "자동", "Automatisch"],
    ["Tối đặc", "Solid dark", "纯深色", "गहरा ठोस", "Oscuro", "داكن معتم", "Sombre opaque", "Escuro sólido", "Тёмный", "濃い暗色", "불투명 어둡게", "Dunkel, deckend"],
    ["Sáng đặc", "Solid light", "纯浅色", "हल्का ठोस", "Claro", "فاتح معتم", "Clair opaque", "Claro sólido", "Светлый", "濃い明色", "불투명 밝게", "Hell, deckend"],
    ["Kính trong", "Clear glass", "透明玻璃", "साफ़ काँच", "Cristal", "زجاج شفاف", "Verre clair", "Vidro claro", "Прозрачно", "透明", "투명", "Klares Glas"],
    ["Tối", "Dark", "深色", "गहरा", "Oscuro", "داكن", "Sombre", "Escuro", "Тёмный", "暗い", "어둡게", "Dunkel"],
    ["Sáng", "Light", "浅色", "हल्का", "Claro", "فاتح", "Clair", "Claro", "Светлый", "明るい", "밝게", "Hell"],
    ["Tối trong", "Dark glass", "深色透明", "गहरा काँच", "Oscuro claro", "داكن شفاف", "Sombre léger", "Escuro leve", "Тёмн. стекло", "暗めの透明", "어두운 유리", "Dunkles Glas"],
    ["Sáng trong", "Light glass", "浅色透明", "हल्का काँच", "Claro suave", "فاتح شفاف", "Clair léger", "Claro leve", "Светл. стекло", "明るい透明", "밝은 유리", "Helles Glas"],
    ["Giọng đọc", "Voices", "语音", "आवाज़ें", "Voces", "الأصوات", "Voix", "Vozes", "Голоса", "音声", "음성", "Stimmen"],
    ["Phông chữ", "Fonts", "字体", "फ़ॉन्ट", "Fuentes", "الخطوط", "Polices", "Fontes", "Шрифты", "フォント", "글꼴", "Schriftart"],
    ["Màu sắc", "Colours", "颜色", "रंग", "Colores", "الألوان", "Couleurs", "Cores", "Цвета", "色", "색상", "Farben"],
    ["Ngôn ngữ", "Languages", "语言", "भाषाएँ", "Idiomas", "اللغات", "Langues", "Idiomas", "Языки", "言語", "언어", "Sprache"],
    ["Tự khớp", "Match", "自动匹配", "मिलान", "Asignar", "مطابقة", "Associer", "Combinar", "Подбор", "自動割当", "자동 매칭", "Automatisch zuordnen"],
    ["mỗi người 1 giọng", "a voice each", "每人一种声音", "सबकी अलग आवाज़", "una voz por persona", "صوت لكل شخص", "une voix chacun", "uma voz cada", "голос каждому", "話者ごとの声", "화자별 음성", "eine Stimme pro Person"],
    ["Nam", "Male", "男", "पुरुष", "Hombre", "ذكر", "Homme", "Homem", "Муж.", "男性", "남성", "Männlich"],
    ["Nữ", "Female", "女", "महिला", "Mujer", "أنثى", "Femme", "Mulher", "Жен.", "女性", "여성", "Weiblich"],
    ["Bắc", "North", "北部", "उत्तर", "Norte", "الشمال", "Nord", "Norte", "север", "北部", "북부", "Nord"],
    ["Trung", "Central", "中部", "मध्य", "Centro", "الوسط", "Centre", "Centro", "центр", "中部", "중부", "Mitte"],
    ["Nam bộ", "South", "南部", "दक्षिण", "Sur", "الجنوب", "Sud", "Sul", "юг", "南部", "남부", "Süd"],
    ["Kính xanh", "Blue glass", "蓝色玻璃", "नीला काँच", "Azul", "زجاج أزرق", "Verre bleu", "Vidro azul", "Синее", "青いガラス", "파란 유리", "Blaues Glas"],
    ["Kính tím", "Violet glass", "紫色玻璃", "बैंगनी काँच", "Violeta", "زجاج بنفسجي", "Verre violet", "Vidro violeta", "Фиолетовое", "紫のガラス", "보라 유리", "Violettes Glas"],
    ["Kính hồng", "Pink glass", "粉色玻璃", "गुलाबी काँच", "Rosa", "زجاج وردي", "Verre rose", "Vidro rosa", "Розовое", "ピンクのガラス", "분홍 유리", "Rosa Glas"],
    ["Kính ngọc", "Jade glass", "玉色玻璃", "जेड काँच", "Jade", "زجاج يشمي", "Verre jade", "Vidro jade", "Нефрит", "翡翠のガラス", "옥색 유리", "Jadeglas"],
    ["Ngọc trai", "Pearl", "珍珠", "मोती", "Perla", "لؤلؤي", "Perle", "Pérola", "Жемчуг", "パール", "진주", "Perlmutt"],
    ["Đen đặc", "Solid black", "纯黑", "ठोस काला", "Negro", "أسود", "Noir opaque", "Preto sólido", "Чёрный", "黒", "검정", "Schwarz, deckend"],
    ["Khi nói tiếng Việt vào micro, dịch sang", "When you speak Vietnamese into the microphone, translate into", "对麦克风说越南语时，翻译成", "माइक में वियतनामी बोलने पर अनुवाद की भाषा", "Al hablar vietnamita al micrófono, traducir al", "عند التحدث بالفيتنامية في الميكروفون، ترجم إلى", "Quand vous parlez vietnamien au micro, traduire en", "Ao falar vietnamita no microfone, traduzir para", "Когда вы говорите по-вьетнамски в микрофон, переводить на", "マイクにベトナム語で話すときの翻訳先", "마이크에 베트남어로 말하면 번역할 언어", "Wenn Sie Vietnamesisch ins Mikrofon sprechen, übersetzen in"],
    ["Anh", "English", "英语", "अंग्रेज़ी", "Inglés", "الإنجليزية", "Anglais", "Inglês", "Английский", "英語", "영어", "Englisch"],
    ["Nhật", "Japanese", "日语", "जापानी", "Japonés", "اليابانية", "Japonais", "Japonês", "Японский", "日本語", "일본어", "Japanisch"],
    ["Trung (tiếng)", "Chinese", "中文", "चीनी", "Chino", "الصينية", "Chinois", "Chinês", "Китайский", "中国語", "중국어", "Chinesisch"],
    ["Hàn", "Korean", "韩语", "कोरियाई", "Coreano", "الكورية", "Coréen", "Coreano", "Корейский", "韓国語", "한국어", "Koreanisch"],
    ["Chỉ phụ đề", "Subtitles only", "仅字幕", "केवल उपशीर्षक", "Solo subtítulos", "الترجمة المكتوبة فقط", "Sous-titres seuls", "Só legendas", "Только субтитры", "字幕のみ", "자막만", "Nur Untertitel"],
    ["Phụ đề và giọng", "Subtitles and voice", "字幕和语音", "उपशीर्षक और आवाज़", "Subtítulos y voz", "ترجمة مكتوبة وصوت", "Sous-titres et voix", "Legendas e voz", "Субтитры и голос", "字幕と音声", "자막과 음성", "Untertitel und Stimme"],
    ["Tắt tiếng gốc", "Original sound off", "关闭原声", "मूल आवाज़ बंद", "Sin sonido original", "كتم الصوت الأصلي", "Son original coupé", "Sem som original", "Исходный звук выключен", "原音オフ", "원음 끔", "Originalton aus"],
    ["Tắt hẳn tiếng gốc khi đọc", "The original is silent while the voice speaks", "朗读时完全静音原声", "पढ़ते समय मूल आवाज़ बंद रहेगी", "El original se silencia mientras habla la voz", "يُكتم الصوت الأصلي أثناء القراءة", "Le son original est coupé pendant la voix", "O original fica mudo durante a voz", "Исходный звук отключается, пока звучит голос", "読み上げ中は原音を消します", "낭독 중에는 원음을 끕니다", "Der Originalton ist beim Vorlesen stumm"],
    ["Hạ nhỏ tiếng gốc khi đọc", "The original is lowered while the voice speaks", "朗读时降低原声", "पढ़ते समय मूल आवाज़ धीमी रहेगी", "El original baja mientras habla la voz", "يُخفض الصوت الأصلي أثناء القراءة", "Le son original baisse pendant la voix", "O original baixa durante a voz", "Исходный звук тише, пока звучит голос", "読み上げ中は原音を下げます", "낭독 중에는 원음을 줄입니다", "Der Originalton wird beim Vorlesen leiser"],
    ["Đang mở model, chờ khoảng 30 giây.\nLần đầu trên máy mới có thể mất vài phút.", "Loading the models, about 30 seconds.\nThe first time on a new computer may take minutes.", "正在加载模型，约需 30 秒。\n在新电脑上首次可能需要几分钟。", "मॉडल खुल रहे हैं, लगभग 30 सेकंड।\nनए कंप्यूटर पर पहली बार कुछ मिनट लग सकते हैं।", "Cargando los modelos, unos 30 segundos.\nLa primera vez puede tardar varios minutos.", "يجري تحميل النماذج، نحو 30 ثانية.\nقد يستغرق أول تشغيل عدة دقائق.", "Chargement des modèles, environ 30 secondes.\nLa première fois peut prendre quelques minutes.", "Carregando os modelos, cerca de 30 segundos.\nNa primeira vez pode levar alguns minutos.", "Загрузка моделей, около 30 секунд.\nПервый запуск может занять несколько минут.", "モデルを読み込み中、約30秒。\n初回は数分かかることがあります。", "모델을 불러오는 중, 약 30초.\n처음에는 몇 분 걸릴 수 있습니다.", "Modelle werden geladen, etwa 30 Sekunden.\nBeim ersten Mal auf einem neuen Computer kann es einige Minuten dauern."],
    ["Đang nghe micro", "Listening to the microphone", "正在聆听麦克风", "माइक सुन रहे हैं", "Escuchando el micrófono", "الاستماع إلى الميكروفون", "Écoute du micro", "Ouvindo o microfone", "Слушаю микрофон", "マイクを聞き取り中", "마이크 듣는 중", "Hört dem Mikrofon zu"],
    ["Đang nghe tiếng máy tính", "Listening to the computer", "正在聆听电脑声音", "कंप्यूटर की आवाज़ सुन रहे हैं", "Escuchando el ordenador", "الاستماع إلى صوت الحاسوب", "Écoute de l’ordinateur", "Ouvindo o computador", "Слушаю звук компьютера", "パソコンの音を聞き取り中", "컴퓨터 소리 듣는 중", "Hört dem Computer zu"],
    ["Đang khôi phục đường nghe", "Restoring the sound input", "正在恢复音频输入", "ध्वनि इनपुट बहाल हो रहा है", "Recuperando la entrada de sonido", "تجري استعادة التقاط الصوت", "Rétablissement de l’écoute", "Restaurando a entrada de som", "Восстанавливаю захват звука", "音声入力を復旧中", "소리 입력 복구 중", "Hörweg wird wiederhergestellt"],
    ["Đang khôi phục phần nhận diện", "Restoring speech recognition", "正在恢复语音识别", "वाक् पहचान बहाल हो रही है", "Recuperando el reconocimiento de voz", "تجري استعادة التعرّف على الكلام", "Rétablissement de la reconnaissance", "Restaurando o reconhecimento de fala", "Восстанавливаю распознавание речи", "音声認識を復旧中", "음성 인식 복구 중", "Spracherkennung wird wiederhergestellt"],
    ["Chưa thấy chữ nào trong kính", "No text under the glass yet", "玻璃下还没有文字", "काँच के नीचे कोई पाठ नहीं मिला", "Aún no hay texto bajo el cristal", "لا يوجد نص تحت الزجاج بعد", "Aucun texte sous le verre", "Nenhum texto sob o vidro", "Под стеклом пока нет текста", "ガラスの下に文字がありません", "유리 아래에 글자가 없습니다", "Noch kein Text im Glas"],
    ["Chưa mở được model dịch", "The translation model did not open", "无法打开翻译模型", "अनुवाद मॉडल नहीं खुला", "No se pudo abrir el modelo de traducción", "تعذّر فتح نموذج الترجمة", "Le modèle de traduction ne s’ouvre pas", "O modelo de tradução não abriu", "Не удалось открыть модель перевода", "翻訳モデルを開けません", "번역 모델을 열 수 없습니다", "Übersetzungsmodell konnte nicht geöffnet werden"],
    ["Không dịch được", "Could not translate", "无法翻译", "अनुवाद नहीं हो सका", "No se pudo traducir", "تعذّرت الترجمة", "Traduction impossible", "Não foi possível traduzir", "Не удалось перевести", "翻訳できません", "번역할 수 없습니다", "Übersetzung fehlgeschlagen"],
    ["Windows đang bật tương phản cao nên nền luôn tối đặc", "High contrast is on in Windows, so the background stays solid dark", "Windows 已开启高对比度，背景保持纯深色", "Windows में हाई कॉन्ट्रास्ट चालू है, इसलिए पृष्ठभूमि गहरी रहती है", "Windows usa contraste alto: el fondo queda oscuro", "التباين العالي مفعّل في Windows، لذا تبقى الخلفية داكنة", "Contraste élevé actif dans Windows : fond toujours sombre", "O alto contraste do Windows está ativo: fundo sempre escuro", "В Windows включена высокая контрастность, фон всегда тёмный", "Windows のハイコントラスト中は背景が暗色に固定されます", "Windows 고대비가 켜져 있어 배경이 항상 어둡습니다", "Windows hat hohen Kontrast an, daher bleibt der Hintergrund dunkel und deckend"],
    ["macOS đang bật tăng tương phản nên nền luôn tối đặc", "Increased contrast is on in macOS, so the background stays solid dark", "macOS 已开启增强对比度，背景保持纯深色", "macOS में बढ़ा कॉन्ट्रास्ट चालू है, इसलिए पृष्ठभूमि गहरी रहती है", "macOS usa más contraste: el fondo queda oscuro", "زيادة التباين مفعّلة في macOS، لذا تبقى الخلفية داكنة", "Contraste accru actif dans macOS : fond toujours sombre", "O contraste do macOS está aumentado: fundo sempre escuro", "В macOS повышена контрастность, фон всегда тёмный", "macOS のコントラスト強調中は背景が暗色に固定されます", "macOS 대비 증가가 켜져 있어 배경이 항상 어둡습니다", "macOS hat erhöhten Kontrast an, daher bleibt der Hintergrund dunkel und deckend"],
    ["Bản cho Mac chưa hạ được tiếng gốc", "The Mac version cannot lower the original sound yet", "Mac 版暂不能降低原声", "Mac संस्करण अभी मूल आवाज़ धीमी नहीं कर सकता", "La versión para Mac aún no baja el sonido original", "إصدار Mac لا يخفض الصوت الأصلي بعد", "La version Mac ne baisse pas encore le son original", "A versão para Mac ainda não baixa o som original", "Версия для Mac пока не приглушает исходный звук", "Mac 版は原音を下げられません", "Mac 버전은 아직 원음을 줄일 수 없습니다", "Die Mac-Version kann den Originalton noch nicht leiser stellen"],
    ["Đọc và dịch sang", "Read and translate into", "朗读并翻译成", "पढ़ें और अनुवाद करें", "Leer y traducir a", "القراءة والترجمة إلى", "Lire et traduire en", "Ler e traduzir para", "Читать и переводить на", "読み上げと翻訳の言語", "읽기 및 번역 언어", "Lesen und übersetzen in"],
    ["Tiếng Đức", "German", "德语", "जर्मन", "Alemán", "الألمانية", "Allemand", "Alemão", "Немецкий", "ドイツ語", "독일어", "Deutsch"],
    ["Hai người nói hai thứ tiếng", "Two people, two languages", "两人两种语言", "दो लोग, दो भाषाएँ", "Dos personas, dos idiomas", "شخصان ولغتان", "Deux personnes, deux langues", "Duas pessoas, duas línguas", "Два человека, два языка", "二人が二言語で話す", "두 사람, 두 언어", "Zwei Personen, zwei Sprachen"],
    ["Ấm", "Warm", "暖色", "गर्म", "Cálido", "دافئ", "Chaud", "Quente", "Тёплый", "暖色", "따뜻함", "Warm"],
    ["Nghe", "Listen", "听", "सुनें", "Escuchar", "استماع", "Écouter", "Ouvir", "Слушать", "聞く", "듣기", "Hören"],
];
fn at(lang: &str) -> usize { LANGS.iter().position(|l| l.0 == lang).unwrap_or(0) }
/// The name of each language in the language picker, written in the language the viewer chose. Rows: the viewer's language; columns: LANGS order (vi, en, zh, hi, es, ar, fr, pt, ru, ja, ko).
const LANG_NAMES: [[&str; 12]; 12] = [
    ["Tiếng Việt", "Tiếng Anh", "Tiếng Trung", "Tiếng Hin-đi", "Tiếng Tây Ban Nha", "Tiếng Ả Rập", "Tiếng Pháp", "Tiếng Bồ Đào Nha", "Tiếng Nga", "Tiếng Nhật", "Tiếng Hàn", "Tiếng Đức"],
    ["Vietnamese", "English", "Chinese", "Hindi", "Spanish", "Arabic", "French", "Portuguese", "Russian", "Japanese", "Korean", "German"],
    ["越南语", "英语", "中文", "印地语", "西班牙语", "阿拉伯语", "法语", "葡萄牙语", "俄语", "日语", "韩语", "德语"],
    ["वियतनामी", "अंग्रेज़ी", "चीनी", "हिन्दी", "स्पेनिश", "अरबी", "फ़्रेंच", "पुर्तगाली", "रूसी", "जापानी", "कोरियाई", "जर्मन"],
    ["vietnamita", "inglés", "chino", "hindi", "español", "árabe", "francés", "portugués", "ruso", "japonés", "coreano", "alemán"],
    ["الفيتنامية", "الإنجليزية", "الصينية", "الهندية", "الإسبانية", "العربية", "الفرنسية", "البرتغالية", "الروسية", "اليابانية", "الكورية", "الألمانية"],
    ["vietnamien", "anglais", "chinois", "hindi", "espagnol", "arabe", "français", "portugais", "russe", "japonais", "coréen", "allemand"],
    ["vietnamita", "inglês", "chinês", "hindi", "espanhol", "árabe", "francês", "português", "russo", "japonês", "coreano", "alemão"],
    ["вьетнамский", "английский", "китайский", "хинди", "испанский", "арабский", "французский", "португальский", "русский", "японский", "корейский", "немецкий"],
    ["ベトナム語", "英語", "中国語", "ヒンディー語", "スペイン語", "アラビア語", "フランス語", "ポルトガル語", "ロシア語", "日本語", "韓国語", "ドイツ語"],
    ["베트남어", "영어", "중국어", "힌디어", "스페인어", "아랍어", "프랑스어", "포르투갈어", "러시아어", "일본어", "한국어", "독일어"],
    ["Vietnamesisch", "Englisch", "Chinesisch", "Hindi", "Spanisch", "Arabisch", "Französisch", "Portugiesisch", "Russisch", "Japanisch", "Koreanisch", "Deutsch"],
];
/// The name of a language in the language the viewer chose.
pub fn lang_name(ui: &str, code: &str) -> &'static str { let c = LANGS.iter().position(|l| l.0 == code).unwrap_or(0); LANG_NAMES[at(ui)][c] }
/// The same words in another language; what has no line here stays as it is. A message may carry a detail after a colon.
pub fn tr(lang: &str, t: &str) -> String {
    let n = at(lang); if n == 0 { return t.trim_end_matches(" (tiếng)").into(); } let find = |t: &str| TEXT.iter().find(|l| l[0] == t).map(|l| l[n].to_string());
    find(t).or_else(|| t.split_once(": ").and_then(|(a, b)| Some(format!("{}: {b}", find(a)?)))).unwrap_or_else(|| t.into())
}
/// Whether a typeface made for Latin letters can write this language. The system's own font reaches the others through its fallbacks.
pub fn latin(lang: &str) -> bool { matches!(at(lang), 0 | 1 | 4 | 6 | 7 | 11) }
/// Letters that join or stand in another order must not be taken apart into words of their own.
pub fn whole(lang: &str) -> bool { matches!(lang, "ar" | "hi") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_is_complete_and_written_once() {
        for (i, l) in TEXT.iter().enumerate() { assert!(l.iter().all(|t| !t.trim().is_empty()), "{}", l[0]); assert!(TEXT[..i].iter().all(|m| m[0] != l[0]), "{} twice", l[0]); assert!(l.iter().all(|t| t.matches('\n').count() == l[0].matches('\n').count()), "{}", l[0]); }
        assert_eq!([tr("en", "Tùy chọn"), tr("vi", "Trung (tiếng)"), tr("ja", "GlossLens"), tr("fr", "Không dịch được: timeout"), tr("xx", "Tùy chọn")], ["Options", "Trung", "GlossLens", "Traduction impossible: timeout", "Tùy chọn"]);
    }
    /// The words of the status line and of the header follow the language, in every language of the buttons.
    #[test]
    fn status_words_follow_the_language() {
        for t in ["Đang nghe", "Đang đọc", "tạm dừng", "đoạn", "Đang nghe micro", "Đang nghe tiếng máy tính", "Đang khôi phục đường nghe", "Đang khôi phục phần nhận diện"] {
            for l in ["en", "zh", "hi", "es", "ar", "fr", "pt", "ru", "ja", "ko", "de"] { assert_ne!(tr(l, t), t, "{t} in {l}"); }
        }
    }
    /// Every word written in the window's code must have a line, apart from a few that are not the app's own.
    #[test]
    fn no_word_of_the_window_is_forgotten() {
        let has = |t: &str| TEXT.iter().any(|l| l[0] == t); let ui = include_str!("ui.rs").replace("\r\n", "\n"); let ui = &ui[..ui.find("#[cfg(test)]\nmod tests").unwrap()]; let mut n = 0;
        for l in ui.lines().map(|l| l.split("// ").next().unwrap()).filter(|l| !l.trim_start().starts_with("///")) { for t in l.split('"').skip(1).step_by(2) {
            if t.is_ascii() || t.starts_with("Trước đây") || t.contains('{') || ["◢", "×", " •", " · ", "Phụ đề Việt"].contains(&t) { continue; } let t = t.replace("\\n", "\n"); for t in t.split(" · ") { n += 1; assert!(has(t), "{t}"); } } }
        assert!(n > 50); for t in crate::emph::STYLES { assert!(has(t), "{t}"); } for l in glass_tokens::Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap().look { assert!(has(&l.name), "{}", l.name); }
        for t in [crate::sys::CONTRAST_ON, "Đang nghe micro", "Chưa thấy chữ nào trong kính", "Chưa mở được model dịch"] { assert!(has(t), "{t}"); }
    }
}
