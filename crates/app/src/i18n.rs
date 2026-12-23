//! The words of the app itself in eleven languages. Vietnamese comes first and is what the code is written in; a line here gives the others.
//! What is translated and read out stays Vietnamese: this is only about buttons and messages.

/// Key for the settings file, and the name in the language itself.
pub const LANGS: [(&str, &str); 11] = [("vi", "Tiếng Việt"), ("en", "English"), ("zh", "中文"), ("hi", "हिन्दी"), ("es", "Español"), ("ar", "العربية"), ("fr", "Français"), ("pt", "Português"), ("ru", "Русский"), ("ja", "日本語"), ("ko", "한국어")];
/// Vietnamese, English, Chinese, Hindi, Spanish, Arabic, French, Portuguese, Russian, Japanese, Korean.
type Line = [&'static str; 11];
const TEXT: &[Line] = &[
    ["Đang nghe", "Listening", "聆听中", "सुन रहे हैं", "Escuchando", "استماع", "Écoute", "Ouvindo", "Слушаю", "聞き取り中", "듣는 중"],
    ["Đang đọc", "Reading", "阅读中", "पढ़ रहे हैं", "Leyendo", "قراءة", "Lecture", "Lendo", "Чтение", "読み取り中", "읽는 중"],
    ["Bật dịch", "Start", "开始翻译", "अनुवाद चालू", "Traducir", "بدء الترجمة", "Traduire", "Traduzir", "Включить", "翻訳を開始", "번역 시작"],
    ["Tắt dịch", "Stop", "停止翻译", "अनुवाद बंद", "Detener", "إيقاف الترجمة", "Arrêter", "Parar", "Выключить", "翻訳を停止", "번역 중지"],
    ["Đè dịch", "Translation", "译文", "अनुवाद", "Traducción", "الترجمة", "Traduction", "Tradução", "Перевод", "訳文", "번역문"],
    ["Song ngữ", "Both", "双语", "दोनों भाषाएँ", "Bilingüe", "ثنائي اللغة", "Bilingue", "Bilíngue", "Оба языка", "対訳", "이중 언어"],
    ["Gốc", "Original", "原文", "मूल पाठ", "Original", "الأصل", "Original", "Original", "Оригинал", "原文", "원문"],
    ["Máy tính", "Computer", "电脑", "कंप्यूटर", "Ordenador", "الحاسوب", "Ordinateur", "Computador", "Компьютер", "パソコン", "컴퓨터"],
    ["Micro", "Microphone", "麦克风", "माइक", "Micrófono", "الميكروفون", "Micro", "Microfone", "Микрофон", "マイク", "마이크"],
    ["Tạm dừng", "Pause", "暂停", "रोकें", "Pausar", "إيقاف مؤقت", "Pause", "Pausar", "Пауза", "一時停止", "일시정지"],
    ["Quét tiếp", "Resume", "继续", "जारी रखें", "Reanudar", "متابعة", "Reprendre", "Continuar", "Продолжить", "再開", "계속"],
    ["Tùy chọn", "Options", "选项", "विकल्प", "Opciones", "خيارات", "Options", "Opções", "Настройки", "設定", "설정"],
    ["Đóng bảng", "Close", "关闭面板", "बंद करें", "Cerrar", "إغلاق", "Fermer", "Fechar", "Закрыть", "閉じる", "닫기"],
    ["Ẩn nút", "Hide", "隐藏", "छिपाएँ", "Ocultar", "إخفاء", "Masquer", "Ocultar", "Скрыть", "隠す", "숨기기"],
    ["Đọc", "Read out", "朗读", "सुनाएँ", "Leer", "اقرأ", "Lire", "Ler", "Вслух", "読む", "읽기"],
    ["Dừng đọc", "Stop", "停止", "रोकें", "Parar", "توقف", "Stop", "Parar", "Стоп", "停止", "중지"],
    ["Trọn đoạn", "Full text", "整段", "पूरा पैरा", "Párrafos", "فقرات كاملة", "Entiers", "Parágrafos", "Абзацы", "段落全体", "전체 단락"],
    ["Bỏ menu", "No menus", "略过菜单", "मेनू छोड़ें", "Sin menús", "بلا قوائم", "Sans menus", "Sem menus", "Без меню", "メニュー除外", "메뉴 제외"],
    ["Nhấn từ", "Emphasis", "重点", "मुख्य शब्द", "Énfasis", "إبراز", "Accent", "Ênfase", "Акценты", "強調", "강조"],
    ["đoạn", "blocks", "段", "अंश", "bloques", "فقرات", "blocs", "blocos", "блоков", "段落", "단락"],
    ["tạm dừng", "paused", "已暂停", "रुका हुआ", "en pausa", "متوقف", "en pause", "em pausa", "пауза", "一時停止", "일시정지"],
    ["Phụ đề sẽ hiện ở đây", "Subtitles will appear here", "字幕将显示在这里", "उपशीर्षक यहाँ दिखेंगे", "Los subtítulos aparecerán aquí", "ستظهر الترجمة هنا", "Les sous-titres apparaîtront ici", "As legendas aparecerão aqui", "Субтитры появятся здесь", "字幕はここに表示されます", "자막이 여기에 표시됩니다"],
    ["Đậm và đổi màu", "Bold colour", "加粗变色", "गाढ़ा और रंगीन", "Negrita y color", "عريض وملوّن", "Gras coloré", "Negrito e cor", "Жирный цвет", "太字と色", "굵게+색상"],
    ["Tô bút dạ", "Highlighter", "荧光笔", "हाइलाइटर", "Marcador", "قلم تمييز", "Surligneur", "Marca-texto", "Маркер", "蛍光ペン", "형광펜"],
    ["Không nhấn", "Plain", "不强调", "सादा", "Sin énfasis", "بلا إبراز", "Sans accent", "Sem ênfase", "Без акцентов", "強調なし", "강조 없음"],
    ["Đèn rọi", "Spot light", "聚光灯", "स्पॉट लाइट", "Foco de luz", "ضوء مركّز", "Coup de projecteur", "Foco de luz", "Луч света", "スポットライト", "스포트라이트"],
    ["Chuyển sắc", "Gradient", "渐变色", "रंग ढाल", "Degradado", "تدرّج لوني", "Dégradé", "Gradiente", "Градиент", "グラデーション", "그라데이션"],
    ["Phát sáng", "Glow", "发光", "चमक", "Brillo", "توهّج", "Lueur", "Brilho", "Свечение", "発光", "빛남"],
    ["Đọc lướt", "Speed reading", "速读", "तेज़ पढ़ना", "Lectura rápida", "قراءة سريعة", "Lecture rapide", "Leitura rápida", "Быстрое чтение", "速読", "속독"],
    ["Theo chuột", "Follow mouse", "跟随鼠标", "माउस के साथ", "Seguir ratón", "تتبّع المؤشر", "Suivre souris", "Seguir mouse", "За мышью", "マウス追従", "마우스 따라"],
    ["Dải ý chính", "Key points", "要点栏", "मुख्य बिंदु", "Ideas clave", "النقاط الرئيسية", "Points clés", "Pontos-chave", "Главное", "要点バー", "핵심 요약"],
    ["Số", "123", "数字", "अंक", "123", "أرقام", "123", "123", "123", "数字", "숫자"],
    ["Tên", "Names", "名称", "नाम", "Nombres", "أسماء", "Noms", "Nomes", "Имена", "名前", "이름"],
    ["Ý", "Ideas", "要点", "विचार", "Ideas", "أفكار", "Idées", "Ideias", "Идеи", "要点", "요점"],
    ["Ý chính", "Key points", "要点", "मुख्य बिंदु", "Claves", "النقاط", "Points clés", "Pontos", "Главное", "要点", "핵심"],
    ["Xoay núm để chỉnh, lăn chuột để chỉnh từng chút", "Turn a knob, or use the wheel for small steps", "转动旋钮调节，滚轮可微调", "नॉब घुमाएँ, या बारीक बदलाव के लिए व्हील चलाएँ", "Gira el mando o usa la rueda para ajustes finos", "أدر المقبض، أو استخدم العجلة للضبط الدقيق", "Tournez le bouton, ou la molette pour affiner", "Gire o botão ou use a roda para ajustes finos", "Крутите ручку, колесом мыши — точнее", "つまみを回す。ホイールで微調整", "노브를 돌리거나 휠로 미세 조정"],
    ["Giọng Việt", "Vietnamese voice", "越南语语音", "वियतनामी आवाज़", "Voz vietnamita", "الصوت الفيتنامي", "Voix vietnamienne", "Voz vietnamita", "Вьетнамский голос", "ベトナム語音声", "베트남어 음성"],
    ["Tiếng gốc khi đọc", "Original sound", "朗读时的原声", "मूल आवाज़", "Sonido original", "الصوت الأصلي", "Son original", "Som original", "Исходный звук", "読み上げ中の原音", "낭독 중 원음"],
    ["Nền phụ đề", "Subtitle background", "字幕背景", "उपशीर्षक पृष्ठभूमि", "Fondo de subtítulos", "خلفية الترجمة", "Fond des sous-titres", "Fundo da legenda", "Фон субтитров", "字幕の背景", "자막 배경"],
    ["Nền kính", "Glass background", "玻璃背景", "काँच की पृष्ठभूमि", "Fondo del cristal", "خلفية الزجاج", "Fond du verre", "Fundo do vidro", "Фон стекла", "ガラスの背景", "유리 배경"],
    ["Tắt", "Off", "关", "बंद", "No", "إيقاف", "Non", "Não", "Выкл", "オフ", "끔"],
    ["độ to", "volume", "音量", "आवाज़", "volumen", "مستوى الصوت", "volume", "volume", "громкость", "音量", "음량"],
    ["tiếng gốc", "original", "原声", "मूल", "original", "الأصل", "original", "original", "исходный", "原音", "원음"],
    ["còn lại", "remains", "保留", "शेष", "restante", "المتبقي", "restant", "restante", "остаётся", "残り", "남음"],
    ["Đặt lại", "Reset", "重置", "रीसेट", "Restablecer", "إعادة ضبط", "Réinitialiser", "Redefinir", "Сброс", "リセット", "초기화"],
    ["Tự động", "Automatic", "自动", "स्वचालित", "Automático", "تلقائي", "Automatique", "Automático", "Авто", "自動", "자동"],
    ["Tối đặc", "Solid dark", "纯深色", "गहरा ठोस", "Oscuro", "داكن معتم", "Sombre opaque", "Escuro sólido", "Тёмный", "濃い暗色", "불투명 어둡게"],
    ["Sáng đặc", "Solid light", "纯浅色", "हल्का ठोस", "Claro", "فاتح معتم", "Clair opaque", "Claro sólido", "Светлый", "濃い明色", "불투명 밝게"],
    ["Kính trong", "Clear glass", "透明玻璃", "साफ़ काँच", "Cristal", "زجاج شفاف", "Verre clair", "Vidro claro", "Прозрачно", "透明", "투명"],
    ["Tối", "Dark", "深色", "गहरा", "Oscuro", "داكن", "Sombre", "Escuro", "Тёмный", "暗い", "어둡게"],
    ["Sáng", "Light", "浅色", "हल्का", "Claro", "فاتح", "Clair", "Claro", "Светлый", "明るい", "밝게"],
    ["Tối trong", "Dark glass", "深色透明", "गहरा काँच", "Oscuro claro", "داكن شفاف", "Sombre léger", "Escuro leve", "Тёмн. стекло", "暗めの透明", "어두운 유리"],
    ["Sáng trong", "Light glass", "浅色透明", "हल्का काँच", "Claro suave", "فاتح شفاف", "Clair léger", "Claro leve", "Светл. стекло", "明るい透明", "밝은 유리"],
    ["Giọng đọc", "Voices", "语音", "आवाज़ें", "Voces", "الأصوات", "Voix", "Vozes", "Голоса", "音声", "음성"],
    ["Phông chữ", "Fonts", "字体", "फ़ॉन्ट", "Fuentes", "الخطوط", "Polices", "Fontes", "Шрифты", "フォント", "글꼴"],
    ["Màu sắc", "Colours", "颜色", "रंग", "Colores", "الألوان", "Couleurs", "Cores", "Цвета", "色", "색상"],
    ["Ngôn ngữ", "Languages", "语言", "भाषाएँ", "Idiomas", "اللغات", "Langues", "Idiomas", "Языки", "言語", "언어"],
    ["Tự khớp", "Match", "自动匹配", "मिलान", "Asignar", "مطابقة", "Associer", "Combinar", "Подбор", "自動割当", "자동 매칭"],
    ["mỗi người 1 giọng", "a voice each", "每人一种声音", "सबकी अलग आवाज़", "una voz por persona", "صوت لكل شخص", "une voix chacun", "uma voz cada", "голос каждому", "話者ごとの声", "화자별 음성"],
    ["Nam", "Male", "男", "पुरुष", "Hombre", "ذكر", "Homme", "Homem", "Муж.", "男性", "남성"],
    ["Nữ", "Female", "女", "महिला", "Mujer", "أنثى", "Femme", "Mulher", "Жен.", "女性", "여성"],
    ["Bắc", "North", "北部", "उत्तर", "Norte", "الشمال", "Nord", "Norte", "север", "北部", "북부"],
    ["Trung", "Central", "中部", "मध्य", "Centro", "الوسط", "Centre", "Centro", "центр", "中部", "중부"],
    ["Nam bộ", "South", "南部", "दक्षिण", "Sur", "الجنوب", "Sud", "Sul", "юг", "南部", "남부"],
    ["Kính xanh", "Blue glass", "蓝色玻璃", "नीला काँच", "Azul", "زجاج أزرق", "Verre bleu", "Vidro azul", "Синее", "青いガラス", "파란 유리"],
    ["Kính tím", "Violet glass", "紫色玻璃", "बैंगनी काँच", "Violeta", "زجاج بنفسجي", "Verre violet", "Vidro violeta", "Фиолетовое", "紫のガラス", "보라 유리"],
    ["Kính hồng", "Pink glass", "粉色玻璃", "गुलाबी काँच", "Rosa", "زجاج وردي", "Verre rose", "Vidro rosa", "Розовое", "ピンクのガラス", "분홍 유리"],
    ["Kính ngọc", "Jade glass", "玉色玻璃", "जेड काँच", "Jade", "زجاج يشمي", "Verre jade", "Vidro jade", "Нефрит", "翡翠のガラス", "옥색 유리"],
    ["Ngọc trai", "Pearl", "珍珠", "मोती", "Perla", "لؤلؤي", "Perle", "Pérola", "Жемчуг", "パール", "진주"],
    ["Đen đặc", "Solid black", "纯黑", "ठोस काला", "Negro", "أسود", "Noir opaque", "Preto sólido", "Чёрный", "黒", "검정"],
    ["Khi nói tiếng Việt vào micro, dịch sang", "When you speak Vietnamese into the microphone, translate into", "对麦克风说越南语时，翻译成", "माइक में वियतनामी बोलने पर अनुवाद की भाषा", "Al hablar vietnamita al micrófono, traducir al", "عند التحدث بالفيتنامية في الميكروفون، ترجم إلى", "Quand vous parlez vietnamien au micro, traduire en", "Ao falar vietnamita no microfone, traduzir para", "Когда вы говорите по-вьетнамски в микрофон, переводить на", "マイクにベトナム語で話すときの翻訳先", "마이크에 베트남어로 말하면 번역할 언어"],
    ["Anh", "English", "英语", "अंग्रेज़ी", "Inglés", "الإنجليزية", "Anglais", "Inglês", "Английский", "英語", "영어"],
    ["Nhật", "Japanese", "日语", "जापानी", "Japonés", "اليابانية", "Japonais", "Japonês", "Японский", "日本語", "일본어"],
    ["Trung (tiếng)", "Chinese", "中文", "चीनी", "Chino", "الصينية", "Chinois", "Chinês", "Китайский", "中国語", "중국어"],
    ["Hàn", "Korean", "韩语", "कोरियाई", "Coreano", "الكورية", "Coréen", "Coreano", "Корейский", "韓国語", "한국어"],
    ["Chỉ phụ đề", "Subtitles only", "仅字幕", "केवल उपशीर्षक", "Solo subtítulos", "الترجمة المكتوبة فقط", "Sous-titres seuls", "Só legendas", "Только субтитры", "字幕のみ", "자막만"],
    ["Phụ đề và giọng", "Subtitles and voice", "字幕和语音", "उपशीर्षक और आवाज़", "Subtítulos y voz", "ترجمة مكتوبة وصوت", "Sous-titres et voix", "Legendas e voz", "Субтитры и голос", "字幕と音声", "자막과 음성"],
    ["Tắt tiếng gốc", "Original sound off", "关闭原声", "मूल आवाज़ बंद", "Sin sonido original", "كتم الصوت الأصلي", "Son original coupé", "Sem som original", "Исходный звук выключен", "原音オフ", "원음 끔"],
    ["Tắt hẳn tiếng gốc khi đọc", "The original is silent while the voice speaks", "朗读时完全静音原声", "पढ़ते समय मूल आवाज़ बंद रहेगी", "El original se silencia mientras habla la voz", "يُكتم الصوت الأصلي أثناء القراءة", "Le son original est coupé pendant la voix", "O original fica mudo durante a voz", "Исходный звук отключается, пока звучит голос", "読み上げ中は原音を消します", "낭독 중에는 원음을 끕니다"],
    ["Hạ nhỏ tiếng gốc khi đọc", "The original is lowered while the voice speaks", "朗读时降低原声", "पढ़ते समय मूल आवाज़ धीमी रहेगी", "El original baja mientras habla la voz", "يُخفض الصوت الأصلي أثناء القراءة", "Le son original baisse pendant la voix", "O original baixa durante a voz", "Исходный звук тише, пока звучит голос", "読み上げ中は原音を下げます", "낭독 중에는 원음을 줄입니다"],
    ["Đang mở model, chờ khoảng 30 giây.\nLần đầu trên máy mới có thể mất vài phút.", "Loading the models, about 30 seconds.\nThe first time on a new computer may take minutes.", "正在加载模型，约需 30 秒。\n在新电脑上首次可能需要几分钟。", "मॉडल खुल रहे हैं, लगभग 30 सेकंड।\nनए कंप्यूटर पर पहली बार कुछ मिनट लग सकते हैं।", "Cargando los modelos, unos 30 segundos.\nLa primera vez puede tardar varios minutos.", "يجري تحميل النماذج، نحو 30 ثانية.\nقد يستغرق أول تشغيل عدة دقائق.", "Chargement des modèles, environ 30 secondes.\nLa première fois peut prendre quelques minutes.", "Carregando os modelos, cerca de 30 segundos.\nNa primeira vez pode levar alguns minutos.", "Загрузка моделей, около 30 секунд.\nПервый запуск может занять несколько минут.", "モデルを読み込み中、約30秒。\n初回は数分かかることがあります。", "모델을 불러오는 중, 약 30초.\n처음에는 몇 분 걸릴 수 있습니다."],
    ["Đang nghe micro", "Listening to the microphone", "正在聆听麦克风", "माइक सुन रहे हैं", "Escuchando el micrófono", "الاستماع إلى الميكروفون", "Écoute du micro", "Ouvindo o microfone", "Слушаю микрофон", "マイクを聞き取り中", "마이크 듣는 중"],
    ["Đang nghe tiếng máy tính", "Listening to the computer", "正在聆听电脑声音", "कंप्यूटर की आवाज़ सुन रहे हैं", "Escuchando el ordenador", "الاستماع إلى صوت الحاسوب", "Écoute de l’ordinateur", "Ouvindo o computador", "Слушаю звук компьютера", "パソコンの音を聞き取り中", "컴퓨터 소리 듣는 중"],
    ["Đang khôi phục đường nghe", "Restoring the sound input", "正在恢复音频输入", "ध्वनि इनपुट बहाल हो रहा है", "Recuperando la entrada de sonido", "تجري استعادة التقاط الصوت", "Rétablissement de l’écoute", "Restaurando a entrada de som", "Восстанавливаю захват звука", "音声入力を復旧中", "소리 입력 복구 중"],
    ["Đang khôi phục phần nhận diện", "Restoring speech recognition", "正在恢复语音识别", "वाक् पहचान बहाल हो रही है", "Recuperando el reconocimiento de voz", "تجري استعادة التعرّف على الكلام", "Rétablissement de la reconnaissance", "Restaurando o reconhecimento de fala", "Восстанавливаю распознавание речи", "音声認識を復旧中", "음성 인식 복구 중"],
    ["Chưa thấy chữ nào trong kính", "No text under the glass yet", "玻璃下还没有文字", "काँच के नीचे कोई पाठ नहीं मिला", "Aún no hay texto bajo el cristal", "لا يوجد نص تحت الزجاج بعد", "Aucun texte sous le verre", "Nenhum texto sob o vidro", "Под стеклом пока нет текста", "ガラスの下に文字がありません", "유리 아래에 글자가 없습니다"],
    ["Chưa mở được model dịch", "The translation model did not open", "无法打开翻译模型", "अनुवाद मॉडल नहीं खुला", "No se pudo abrir el modelo de traducción", "تعذّر فتح نموذج الترجمة", "Le modèle de traduction ne s’ouvre pas", "O modelo de tradução não abriu", "Не удалось открыть модель перевода", "翻訳モデルを開けません", "번역 모델을 열 수 없습니다"],
    ["Không dịch được", "Could not translate", "无法翻译", "अनुवाद नहीं हो सका", "No se pudo traducir", "تعذّرت الترجمة", "Traduction impossible", "Não foi possível traduzir", "Не удалось перевести", "翻訳できません", "번역할 수 없습니다"],
    ["Windows đang bật tương phản cao nên nền luôn tối đặc", "High contrast is on in Windows, so the background stays solid dark", "Windows 已开启高对比度，背景保持纯深色", "Windows में हाई कॉन्ट्रास्ट चालू है, इसलिए पृष्ठभूमि गहरी रहती है", "Windows usa contraste alto: el fondo queda oscuro", "التباين العالي مفعّل في Windows، لذا تبقى الخلفية داكنة", "Contraste élevé actif dans Windows : fond toujours sombre", "O alto contraste do Windows está ativo: fundo sempre escuro", "В Windows включена высокая контрастность, фон всегда тёмный", "Windows のハイコントラスト中は背景が暗色に固定されます", "Windows 고대비가 켜져 있어 배경이 항상 어둡습니다"],
    ["macOS đang bật tăng tương phản nên nền luôn tối đặc", "Increased contrast is on in macOS, so the background stays solid dark", "macOS 已开启增强对比度，背景保持纯深色", "macOS में बढ़ा कॉन्ट्रास्ट चालू है, इसलिए पृष्ठभूमि गहरी रहती है", "macOS usa más contraste: el fondo queda oscuro", "زيادة التباين مفعّلة في macOS، لذا تبقى الخلفية داكنة", "Contraste accru actif dans macOS : fond toujours sombre", "O contraste do macOS está aumentado: fundo sempre escuro", "В macOS повышена контрастность, фон всегда тёмный", "macOS のコントラスト強調中は背景が暗色に固定されます", "macOS 대비 증가가 켜져 있어 배경이 항상 어둡습니다"],
    ["Bản cho Mac chưa hạ được tiếng gốc", "The Mac version cannot lower the original sound yet", "Mac 版暂不能降低原声", "Mac संस्करण अभी मूल आवाज़ धीमी नहीं कर सकता", "La versión para Mac aún no baja el sonido original", "إصدار Mac لا يخفض الصوت الأصلي بعد", "La version Mac ne baisse pas encore le son original", "A versão para Mac ainda não baixa o som original", "Версия для Mac пока не приглушает исходный звук", "Mac 版は原音を下げられません", "Mac 버전은 아직 원음을 줄일 수 없습니다"],
    ["Đọc và dịch sang", "Read and translate into", "朗读并翻译成", "पढ़ें और अनुवाद करें", "Leer y traducir a", "القراءة والترجمة إلى", "Lire et traduire en", "Ler e traduzir para", "Читать и переводить на", "読み上げと翻訳の言語", "읽기 및 번역 언어"],
    ["Tiếng Đức", "German", "德语", "जर्मन", "Alemán", "الألمانية", "Allemand", "Alemão", "Немецкий", "ドイツ語", "독일어"],
];
fn at(lang: &str) -> usize { LANGS.iter().position(|l| l.0 == lang).unwrap_or(0) }
/// The name of each language in the language picker, written in the language the viewer chose. Rows: the viewer's language; columns: LANGS order (vi, en, zh, hi, es, ar, fr, pt, ru, ja, ko).
const LANG_NAMES: [[&str; 11]; 11] = [
    ["Tiếng Việt", "Tiếng Anh", "Tiếng Trung", "Tiếng Hin-đi", "Tiếng Tây Ban Nha", "Tiếng Ả Rập", "Tiếng Pháp", "Tiếng Bồ Đào Nha", "Tiếng Nga", "Tiếng Nhật", "Tiếng Hàn"],
    ["Vietnamese", "English", "Chinese", "Hindi", "Spanish", "Arabic", "French", "Portuguese", "Russian", "Japanese", "Korean"],
    ["越南语", "英语", "中文", "印地语", "西班牙语", "阿拉伯语", "法语", "葡萄牙语", "俄语", "日语", "韩语"],
    ["वियतनामी", "अंग्रेज़ी", "चीनी", "हिन्दी", "स्पेनिश", "अरबी", "फ़्रेंच", "पुर्तगाली", "रूसी", "जापानी", "कोरियाई"],
    ["vietnamita", "inglés", "chino", "hindi", "español", "árabe", "francés", "portugués", "ruso", "japonés", "coreano"],
    ["الفيتنامية", "الإنجليزية", "الصينية", "الهندية", "الإسبانية", "العربية", "الفرنسية", "البرتغالية", "الروسية", "اليابانية", "الكورية"],
    ["vietnamien", "anglais", "chinois", "hindi", "espagnol", "arabe", "français", "portugais", "russe", "japonais", "coréen"],
    ["vietnamita", "inglês", "chinês", "hindi", "espanhol", "árabe", "francês", "português", "russo", "japonês", "coreano"],
    ["вьетнамский", "английский", "китайский", "хинди", "испанский", "арабский", "французский", "португальский", "русский", "японский", "корейский"],
    ["ベトナム語", "英語", "中国語", "ヒンディー語", "スペイン語", "アラビア語", "フランス語", "ポルトガル語", "ロシア語", "日本語", "韓国語"],
    ["베트남어", "영어", "중국어", "힌디어", "스페인어", "아랍어", "프랑스어", "포르투갈어", "러시아어", "일본어", "한국어"],
];
/// The name of a language in the language the viewer chose.
pub fn lang_name(ui: &str, code: &str) -> &'static str { let c = LANGS.iter().position(|l| l.0 == code).unwrap_or(0); LANG_NAMES[at(ui)][c] }
/// The same words in another language; what has no line here stays as it is. A message may carry a detail after a colon.
pub fn tr(lang: &str, t: &str) -> String {
    let n = at(lang); if n == 0 { return t.trim_end_matches(" (tiếng)").into(); } let find = |t: &str| TEXT.iter().find(|l| l[0] == t).map(|l| l[n].to_string());
    find(t).or_else(|| t.split_once(": ").and_then(|(a, b)| Some(format!("{}: {b}", find(a)?)))).unwrap_or_else(|| t.into())
}
/// Whether a typeface made for Latin letters can write this language. The system's own font reaches the others through its fallbacks.
pub fn latin(lang: &str) -> bool { matches!(at(lang), 0 | 1 | 4 | 6 | 7) }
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
    /// Every word written in the window's code must have a line, apart from a few that are not the app's own.
    #[test]
    fn no_word_of_the_window_is_forgotten() {
        let has = |t: &str| TEXT.iter().any(|l| l[0] == t); let ui = include_str!("ui.rs"); let ui = &ui[..ui.find("#[cfg(test)]\nmod tests").unwrap()]; let mut n = 0;
        for l in ui.lines().map(|l| l.split("// ").next().unwrap()).filter(|l| !l.trim_start().starts_with("///")) { for t in l.split('"').skip(1).step_by(2) {
            if t.is_ascii() || t.starts_with("Trước đây") || t.contains('{') || ["◢", "×", " •", " · ", "Phụ đề Việt"].contains(&t) { continue; } let t = t.replace("\\n", "\n"); for t in t.split(" · ") { n += 1; assert!(has(t), "{t}"); } } }
        assert!(n > 50); for t in crate::emph::STYLES { assert!(has(t), "{t}"); } for l in glass_tokens::Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap().look { assert!(has(&l.name), "{}", l.name); }
        for t in [crate::sys::CONTRAST_ON, "Đang nghe micro", "Chưa thấy chữ nào trong kính", "Chưa mở được model dịch"] { assert!(has(t), "{t}"); }
    }
}
