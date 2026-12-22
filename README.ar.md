<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="">
</p>

<h1 align="center">KONRaiPlay</h1>
 
<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/Alfyus/KONRaiPlay?style=flat-square&color=ffe45c&labelColor=1f242b" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-1f242b?style=flat-square" alt="Windows, macOS, Linux, Android">
  <img src="https://img.shields.io/badge/size-~6%20MB-1f242b?style=flat-square" alt="About 6 MB">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-1f242b?style=flat-square" alt="GPL-3.0"></a>
</p>
 
<p align="center">
 العربية · <a href="README.md">🇮🇹 Leggi in Italiano</a> · <a href="README.en.md">🇬🇧 Read in English</a>
</p>

<p align="center">
  <img src="docs/Screenshot.png" width="780" alt="KONdata cleaner showing the GPS position, phone model and author name found inside a photo">
</p>
 
<div dir="rtl">
 
برنامج لمشاهدة RaiPlay وRaiPlay Sound على Windows وmacOS وLinux وAndroid: شاهد البث المباشر، وابحث عن البرامج والبودكاست، ونزّل الحلقات (أو جزءًا منها فقط، بقصّ دقيق بالثانية).
بلا حساب، وبلا إعلانات، ولا شيء يعمل في الخلفية.
 
**بلا أدوات تتبّع، وبلا ملفات تعريف ارتباط (cookies).**
 
مكتوب بلغة Rust مع Tauri، ولذلك فهو خفيف: بلا Electron، وبلا نسخة Chromium مدمجة.
 
## خارج إيطاليا
 
للأسف، كثير من قنوات RaiPlay وبرامجها متاح داخل إيطاليا فقط بسبب حقوق البث. من الخارج تكون معظم القنوات المباشرة وجزء كبير من المحتوى محجوبة: هذا ليس خللًا في التطبيق.
 
إذا لم تكن في إيطاليا، يمكنك استخدام VPN بخادم إيطالي. من حيث القيمة مقابل السعر أنصح بـ [Mullvad VPN](https://mullvad.net/en) أو [Proton VPN](https://protonvpn.com/): تحتاج إلى الخطة المدفوعة، لأن الخطة المجانية لا تشمل إيطاليا. وانتبه إلى أن Rai تحجب أحيانًا شبكات VPN أيضًا.
 
## ماذا يفعل
 
- بث مباشر لجميع قنوات Rai، مع عرض ما يُبث الآن
- البحث في المحتوى (برامج ومسلسلات وأفلام) مع المواسم والحلقات
- بودكاست RaiPlay Sound ضمن البحث نفسه: شغّلها عبر mpv ونزّلها بصيغة MP3
- التنزيل مع اختيار الجودة والترجمة النصية
- تنزيل مقطع محدد بدقة (مثلًا من 12:30 إلى 25:00) بدلًا من الفيديو كاملًا
- قائمة انتظار للتنزيلات تعرض التقدم والسرعة، مع زر للإلغاء
- واجهة بالإيطالية أو الإنجليزية، بمظهر داكن أو فاتح (من الإعدادات)
 
## ما الذي لا يفعله
 
المحتوى المحمي بتقنية DRM (كثير من الأفلام، وبعض المسلسلات، والأحداث الرياضية) **غير مدعوم** ولن يُدعم.
يكتشف التطبيق ذلك قبل البدء ويخبرك به. تجاوز حماية DRM غير قانوني، وليس أمرًا يهمّني القيام به.
 
يعمل التطبيق فقط مع ما تتيحه Rai أصلًا مجانًا ودون تشفير، وهو معظم المحتوى. في RaiPlay Sound تتطلب بعض الحلقات الكاملة حسابًا لدى Rai: هذه لا يمكن تنزيلها، لأن التطبيق لا يسجّل الدخول.
 
## الخصوصية، بصراحة
 
عبارة «بلا أدوات تتبّع، وبلا ملفات تعريف ارتباط» تعني ما يلي:
 
- لا يحمّل التطبيق أيًّا من نصوص التحليلات وقياس الجمهور الموجودة في موقع RaiPlay
- لا ملفات تعريف ارتباط، لا في عميل HTTP ولا في yt-dlp (<code dir="ltr">--no-cookies</code>)، ولا تسجيل دخول
- قيمة User-Agent عامة واحدة للجميع، وبلا معرّف للجهاز
- الصور المصغّرة تمر أيضًا عبر الواجهة الخلفية (backend)، لا عبر WebView
- **البحث محلي**: ينزّل التطبيق قائمة البرامج (وقائمة البودكاست) مرة واحدة ويبحث فيها على جهازك، فلا تعرف Rai عمّ تبحث. أما البودكاست فقائمته تحتوي على المعرّفات فقط، لذلك يُطلب عنوان النتائج وغلافها من Rai بعد ذلك: ترى Rai أي بودكاست ظهر لك، لا ما كتبته
- لا يجمع بيانات الاستخدام ولا يرسلها (telemetry)
- الخوادم الوحيدة التي يتصل بها التطبيق غير خوادم Rai هي إصدارات GitHub، وفقط لتنزيل yt-dlp وffmpeg وmpv أو تحديثها (انظر أدناه)
 
ما **لا يمكنك** تجنّبه: للحصول على الفيديو لا بد من الاتصال بخوادم Rai، ولذلك ترى Rai عنوان IP الخاص بك وما تشاهده. إذا كان ذلك يزعجك، يمكنك ضبط proxy أو VPN من الإعدادات (يجب أن يكون مخرجه في إيطاليا، وإلا حُجب كثير من المحتوى).
 
ملاحظة: لا يدعم mpv خوادم SOCKS الوكيلة. إذا ضبطت واحدًا منها، تمر التنزيلات عبره لكن التشغيل يُمنع، بدلًا من أن يبدأ دون proxy من غير علمك.
 
## التنزيل
 
الملفات التنفيذية موجودة في صفحة [Releases](https://github.com/Alfyus/KONRaiPlay/releases):
 
- **Windows**: الملف `KONRaiPlay_x.y.z_x64-setup.exe` (أو <code dir="ltr">.msi</code>)
- **macOS**: ملف <code dir="ltr">.dmg</code> لأجهزة Apple Silicon (`aarch64`) أو Intel (`x64`)
- **Linux**: ملف <code dir="ltr">.AppImage</code> (يعمل على أي توزيعة)، أو <code dir="ltr">.deb</code> أو <code dir="ltr">.rpm</code>
- **Android**: الملف `KONRaiPlay_x.y.z_android.apk`
 
التطبيق غير موقّع، ولذلك:
 
- على Windows قد يعترض SmartScreen: اختر <span dir="ltr">"More info" > "Run anyway"</span>
- على Android يجب السماح بالتثبيت من «مصادر غير معروفة» للتطبيق الذي تفتح به ملف APK (المتصفح أو مدير الملفات)
- على macOS، عند التشغيل الأول تظهر رسالة بأنه لا يمكن التحقق من المطوّر: افتح <span dir="ltr">System Settings > Privacy & Security</span> واضغط <span dir="ltr">"Open Anyway"</span>. أما إذا قال إن التطبيق تالف، فهذا هو الحجر الذي يفرضه Gatekeeper:
 
</div>
 
```
xattr -cr /Applications/KONRaiPlay.app
```
 
<div dir="rtl">
 
تُبنى الإصدارات عبر GitHub Actions (الملف <code dir="ltr">.github/workflows/release.yml</code>): شغّلها من <span dir="ltr">Actions > release > Run workflow</span> فتُنشأ مسودة إصدار (draft) برقم الإصدار المحدد في `tauri.conf.json`.
 
## Android
 
لا تتوفر yt-dlp وffmpeg وmpv على Android، لذلك يقوم التطبيق بالعمل بنفسه:
 
- تُشغَّل الفيديوهات والبث المباشر داخل التطبيق عبر [hls.js](https://github.com/video-dev/hls.js) (يمر البث عبر الواجهة الخلفية، أي بقيمة User-Agent نفسها وبالـ proxy نفسه)
- يتولى التنزيل برنامج HLS مدمج (`hls.rs` و`native.rs`) يدعم تشفير AES-128 الذي تستخدمه Rai في جزء من المحتوى
- تُحفظ الفيديوهات بصيغة <code dir="ltr">.ts</code> (تُفتح في VLC)، والبودكاست بصيغة MP3 عندما توفّرها Rai، وهذا هو الحال دائمًا تقريبًا
- القص حسب الوقت تقريبي بفارق بضع ثوانٍ، لأن البث مقسّم إلى أجزاء، ومن دون ffmpeg لا يمكن القص داخل الجزء الواحد
- تُحفظ الملفات في `Download` افتراضيًا؛ ومن الإعدادات يفتح زر "Choose" مدير ملفات الهاتف ويمكنك اختيار أي مجلد. للكتابة فيه يطلب التطبيق إذن "All files access" (لهذا الغرض فقط: من دونه تبقى التنزيلات في `Download`)
 
## المتطلبات
 
تقوم بالعمل الثقيل ثلاثة برامج خارجية: [yt-dlp](https://github.com/yt-dlp/yt-dlp) للتنزيل، و[ffmpeg](https://ffmpeg.org/) لدمج الصوت والصورة وللقص الدقيق، و[mpv](https://mpv.io/) للتشغيل.
 
**لا حاجة إلى تثبيتها بنفسك.** عند التشغيل الأول يتحقق التطبيق من وجودها وينزّل الناقص منها إلى مجلد بياناته، من الإصدارات الرسمية:
 
| | Windows | macOS | Linux |
|---|---|---|---|
| yt-dlp | [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) | المصدر نفسه | المصدر نفسه |
| ffmpeg | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) | [eugeneware/ffmpeg-static](https://github.com/eugeneware/ffmpeg-static) | BtbN/FFmpeg-Builds |
| mpv | [mpv-player/mpv](https://github.com/mpv-player/mpv/releases) | mpv-player/mpv | مدير الحزم |
 
عندما ينشر المصدر قيم التحقق (yt-dlp، ونسخة ffmpeg من BtbN، وmpv) يُفحص الملف بخوارزمية SHA-256 قبل استخدامه، وإذا لم يتطابق يُحذف. يمر التنزيل عبر الـ proxy الخاص بك إن ضبطت واحدًا.
 
على Linux لا توجد نسخة محمولة رسمية من mpv، لذلك يجب تثبيته من توزيعتك (`sudo apt install mpv` أو `sudo dnf install mpv` وما شابه). حزمتا <code dir="ltr">.deb</code> و<code dir="ltr">.rpm</code> تثبّتانه تلقائيًا كاعتمادية، أما AppImage فلا.
 
إذا كنت تفضّل استخدام نسخك الخاصة (المثبّتة مثلًا عبر Scoop أو Homebrew)، فيكفي أن تكون في PATH، أو أن تحدد مسارها في الإعدادات: في هذه الحالة لا ينزّل التطبيق شيئًا.
 
يحتاج yt-dlp إلى تحديث متكرر، لأنه أول ما يتعطل عندما تغيّر Rai شيئًا. ستجد في الإعدادات زر "Re-download / update".
 
## البناء من المصدر
 
تحتاج إلى Rust (الإصدار 1.80 أو أحدث) وإلى Tauri CLI:
 
</div>
 
```
cargo install tauri-cli --version "^2"
```
 
<div dir="rtl">
 
ثم من مجلد المشروع:
 
</div>
 
```
cargo tauri dev      # run in development mode
cargo tauri build    # build the installer in src-tauri/target/release/bundle
```
 
<div dir="rtl">
 
الأمر الأول يشغّل التطبيق في وضع التطوير، والثاني يبني ملف التثبيت.
 
على Linux تحتاج أيضًا إلى مكتبات WebKitGTK، انظر [متطلبات Tauri](https://v2.tauri.app/start/prerequisites/).
 
## بنية المشروع
 
| الملف | الوظيفة |
|---|---|
| <code dir="ltr">src/</code> | الواجهة (`index.html` و`style.css` و`main.js`، و`i18n.js` للترجمات) |
| <code dir="ltr">src-tauri/src/rai.rs</code> | قراءة المحتوى من ملفات JSON الخاصة بـ RaiPlay |
| <code dir="ltr">src-tauri/src/sound.rs</code> | بودكاست RaiPlay Sound |
| <code dir="ltr">src-tauri/src/relinker.rs</code> | الحصول على رابط البث، واكتشاف DRM والحجب الجغرافي |
| <code dir="ltr">src-tauri/src/download.rs</code> | قائمة انتظار التنزيلات وإدارة yt-dlp |
| <code dir="ltr">src-tauri/src/tools.rs</code> | التثبيت التلقائي لـ yt-dlp وffmpeg وmpv |
| <code dir="ltr">src-tauri/src/hls.rs</code> | تحليل قوائم HLS وفك تشفيرها (Android) |
| <code dir="ltr">src-tauri/src/native.rs</code> | التنزيل دون yt-dlp وffmpeg (Android) |
| <code dir="ltr">src-tauri/src/proxy.rs</code> | وكيل HLS للمشغّل المدمج (Android) |
| <code dir="ltr">src-tauri/src/android_fs.rs</code> | إذن الملفات واختيار المجلد (Android) |
| <code dir="ltr">src-tauri/src/player.rs</code> | تشغيل mpv |
| <code dir="ltr">src-tauri/src/net.rs</code> | عميل HTTP (بلا cookies، وقيمة User-Agent ثابتة، وproxy) |
| <code dir="ltr">src-tauri/src/settings.rs</code> | الإعدادات المحفوظة محليًا |
| <code dir="ltr">src-tauri/android/</code> | `MainActivity` (أشرطة النظام) و`KonFsPlugin` (مدير الملفات)، ينسخهما البناء إلى مشروع Android |
 
## عندما يتوقف عن العمل
 
لا توفّر Rai واجهة برمجية (API) عامة: يستخدم التطبيق ملفات JSON نفسها التي يستخدمها الموقع، ومن حين لآخر تغيّرها Rai دون إشعار.
إذا توقف تحميل المحتوى أو البث المباشر، فالمشكلة شبه مؤكدة في `rai.rs` أو `sound.rs` أو `relinker.rs`. أما إذا فشلت التنزيلات، فجرّب أولًا تحديث yt-dlp (من <span dir="ltr">Settings > "Re-download / update"</span>).
 
بلاغات الأخطاء مرحّب بها، والأفضل أن ترفق رابط صفحة RaiPlay التي لا تعمل.
 
## خطط قادمة
 
- تشغيل mpv داخل نافذة التطبيق بدلًا من نافذة منفصلة
- الراديو المباشر (Radio 1 و2 و3...)
- دليل برامج القنوات
 
## الترخيص
 
GPL-3.0-or-later. انظر [LICENSE](LICENSE).
 
مكتبة مضمّنة: [hls.js](https://github.com/video-dev/hls.js) (بترخيص Apache-2.0، في المجلد <code dir="ltr">src/vendor/</code>).
 
لا ينتسب KONRaiPlay بأي شكل إلى Rai - Radiotelevisione Italiana. وRaiPlay علامة تجارية مملوكة لـ Rai. استخدمه استخدامًا شخصيًا ووفقًا لشروط الخدمة.
 
</div>
 
