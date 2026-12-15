<img align="right" src="../assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none" dir="rtl">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    يكتم صوت الألعاب والتطبيقات التي تختارها تلقائيًا عند الانتقال إلى نافذة أخرى،<br>
    ويعيد الصوت عندما تعود إلى اللعبة أو التطبيق.
  </li>
</ul>

<br clear="right">

<div align="center" dir="rtl">
  <p dir="ltr">
    <a href="../README.md"><img src="https://img.shields.io/badge/English-485665?style=flat" alt="English"></a>
    <a href="README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-485665?style=flat" alt="한국어"></a>
    <a href="README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-485665?style=flat" alt="日本語"></a>
    <a href="README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-485665?style=flat" alt="简体中文"></a>
    <a href="README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-485665?style=flat" alt="Español"></a>
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-2563a1?style=flat" alt="Arabic"></a>
  </p>
  <p dir="ltr">
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="تنزيل UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="تنزيل أحدث ملف ZIP لنظام Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="أحدث إصدار"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="ترخيص Apache-2.0"></a>
  </p>

  <br>
  <p dir="ltr"><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_ar.png" width="800" alt="نافذة UnfocusMute الرئيسية">
  </p>
</div>

---

<div dir="rtl">

<br>

## ما هو UnfocusMute؟

UnfocusMute تطبيق خفيف يعمل من علبة النظام في Windows. يكتم صوت الألعاب والتطبيقات التي تختارها تلقائيًا عندما تنتقل إلى الخلفية، ويعيد الصوت عندما تعود إلى المقدمة.

يفيدك هذا خصوصًا عندما لا تتيح اللعبة كتم صوتها في الخلفية وتريد تركها قيد التشغيل والانتقال باستخدام <span dir="ltr"><kbd>Alt</kbd>+<kbd>Tab</kbd></span> لإنجاز عمل آخر. ويمكنك أيضًا استخدامه مع أي تطبيق آخر، بما في ذلك متصفحك.

UnfocusMute تطبيق أصلي لنظام Windows مكتوب بلغة Rust. يبلغ حجم ملفه التنفيذي نحو 500 كيلوبايت. يمكنك تشغيله مباشرة من دون تثبيت التطبيق أو الحاجة إلى بيئة تشغيل إضافية.

<br>

## التنزيل

يعمل على Windows 10 (الإصدار 1703 أو أحدث) وعلى Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="تنزيل UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-ar.svg" alt="تنزيل لنظام ⁦Windows (x64)⁩"></a>

فكّ ضغط ملف ZIP وانقل مجلد <code dir="ltr">UnfocusMute-windows-x64</code> إلى المكان الذي تفضله.<br>
ثم شغّل الملف ذا الامتداد <code dir="ltr">.exe</code> من ذلك المجلد (مثل <code dir="ltr">UnfocusMute-v2.0.0.exe</code>).

> **ملاحظة:** نظرًا لارتفاع تكلفة توقيع البرمجيات، يُوزَّع ملف Windows التنفيذي من دون توقيع. لذلك قد يظهر تحذير من SmartScreen أو تحذير «ناشر غير معروف» عند تشغيله لأول مرة. للتحقق من مصدر الملف وسلامته، راجع [الشفافية والتحقق من ملفات الإصدار](#الشفافية-والتحقق-من-ملفات-الإصدار).

<br>

## الاستخدام

1. شغّل UnfocusMute.
2. شغّل اللعبة أو التطبيق الذي تريد تسجيله، ثم شغّل صوتًا فيه ليظهر في قائمة `تطبيقات تستخدم الصوت`.
3. عُد إلى UnfocusMute، ثم اختر التطبيق من القائمة أو اكتب اسم ملفه واضغط على `تسجيل`.

هكذا يكتمل الإعداد!

> **ألا يظهر التطبيق في القائمة؟** بدّل من `تطبيقات تستخدم الصوت` إلى `كل التطبيقات` لعرض جميع التطبيقات قيد التشغيل.<br>
> إذا لم تعرف اسم ملف التطبيق، [فإليك طريقة العثور عليه](#معرفة-اسم-ملف-التطبيق).

### معرفة اسم ملف التطبيق

1. شغّل اللعبة أو التطبيق الذي تريد تسجيله، ثم افتح إدارة المهام في Windows.
2. في `العمليات`، رتّب القائمة حسب استهلاك <code dir="ltr">CPU</code> من الأعلى إلى الأدنى، ثم انقر بزر الماوس الأيمن على التطبيق المطلوب واختر `خصائص`.
3. تحقّق من اسم الملف مع امتداده في نافذة الخصائص، مثل `game.exe`.

### نصائح

- إذا ظهر باقي اسم الملف بلون باهت في مربع البحث، فاضغط على <code dir="ltr">Tab</code> أو <code dir="ltr">Enter</code> لإكمال الاسم تلقائيًا.
- في قائمة التطبيقات المسجّلة، حدّد تطبيقًا أو أكثر، ثم انقر بزر الماوس الأيمن لإيقاف مراقبة ما حدّدته مؤقتًا أو استئنافها.
- للتحكم في UnfocusMute من دون ماوس، استخدم مفتاح <code dir="ltr">Tab</code> ومفاتيح الأسهم <span dir="ltr"><code>←</code> <code>↑</code> <code>↓</code> <code>→</code></span> ومفتاح <code dir="ltr">Enter</code>.
- اسحب التطبيقات المسجّلة لترتيبها في القائمة. ولتحريك التطبيق المحدّد موضعًا واحدًا لأعلى أو لأسفل، اضغط على <code dir="ltr">Ctrl+↑</code> أو <code dir="ltr">Ctrl+↓</code>.
- اضغط باستمرار على <code dir="ltr">Ctrl</code> أثناء النقر لتحديد التطبيقات واحدًا واحدًا، أو انقر على التطبيق الأول ثم على الأخير مع الضغط على <code dir="ltr">Shift</code> لتحديد مجموعة متتالية.
- لإضافة ملاحظة، انقر نقرًا مزدوجًا على التطبيق في قائمة التطبيقات المسجّلة، أو انقر عليه بزر الماوس الأيمن واختر `تعديل الملاحظة`.
- إذا كتمت صوت تطبيق يدويًا، يُبقي UnfocusMute صوته مكتومًا. وإذا كان للتطبيق عدة جلسات صوتية، فيمكنك بهذه الطريقة الاستماع إلى جلسة واحدة فقط. أوقف المراقبة مؤقتًا، ثم اكتم صوت بقية جلسات التطبيق في `خالط مستوى الصوت` في Windows، وبعدها استأنف المراقبة.

<br>

## استكشاف الأخطاء وإصلاحها

**لا أسمع صوت التطبيق:** إذا أُغلق UnfocusMute بشكل غير متوقع، فقد يظل التطبيق مكتومًا. افتح `خالط مستوى الصوت` في Windows وألغِ كتم صوت ذلك التطبيق.

**إذا ظهرت رسالة خطأ أعلى النافذة الرئيسية،** فانقر عليها للاطلاع على شرح الخطأ ومعلومات التشخيص.

إذا استمرت المشكلة، [فافتح بلاغًا على GitHub](https://github.com/ilsd7/UnfocusMute/issues/new/choose).

إذا كنت تشتبه في وجود ثغرة أمنية، فلا تنشر التفاصيل في بلاغ عام. اتّبع الإرشادات الواردة في [SECURITY.md](../SECURITY.md) للإبلاغ عنها بشكل خاص.

<br>

## معلومات مفيدة

**التوافق مع أنظمة مكافحة الغش:** يحدّد UnfocusMute النافذة النشطة عبر Windows ويستخدم Core Audio لكتم الصوت وإلغاء كتمه. ولأنه يعمل خارج عملية اللعبة، نتوقع أن يتوافق مع معظم أنظمة مكافحة الغش، لكن لا يمكننا ضمان التوافق مع كل لعبة.

**التسجيل باستخدام PID:** يشمل التسجيل افتراضيًا جميع العمليات التي تحمل اسم الملف نفسه. لكتم صوت عملية واحدة منها فقط، فعّل خيار `PID` واختر تلك العملية من القائمة. إذا تغيّر معرّف العملية عند إعادة تشغيل التطبيق، فستحتاج إلى تسجيل المعرّف الجديد.

في Windows، قد يختلف معرّف العملية التي تملك الجلسة الصوتية عن معرّف العملية التي تملك النافذة النشطة، لذلك لا يكفي معرّف العملية وحده دائمًا لتحديد النافذة التي يصدر منها الصوت. إذا انتقلت إلى نافذة عملية أخرى تحمل اسم الملف نفسه، يعتبر UnfocusMute أنك عدت إلى التطبيق المسجّل ويلغي كتم صوته. لا يمكنك إبقاء نسخة واحدة مكتومة أثناء استخدام نافذة أخرى من الملف التنفيذي نفسه. وعندما تعمل في تطبيق آخر، يظل بإمكانك كتم صوت العملية المسجّلة وحدها وسماع النسخ الأخرى.

<br>

## ملف الإعدادات

إذا احتجت إلى فحص ملف الإعدادات مباشرة أو نسخه احتياطيًا، فانقر على زر `فتح مجلد الإعدادات` من شاشة الإعدادات. يفتح مستكشف الملفات مجلد <code dir="ltr">%APPDATA%\UnfocusMute</code> حيث تُحفظ الإعدادات.

يمكنك أيضًا تعديل <code dir="ltr">config.json</code> مباشرة. عند إصلاح ملف إعدادات تالف تلقائيًا، يحفظ UnfocusMute نسخة احتياطية من الملف الأصلي باسم <code dir="ltr">config.invalid-&lt;timestamp&gt;.json</code>، ثم ينشئ ملفًا جديدًا بالإعدادات المستخدمة حاليًا أو بالقيم الافتراضية.

<br>

## الأمان والخصوصية

UnfocusMute تطبيق يعمل محليًا بالكامل. يعمل بشكل طبيعي حتى من دون اتصال بالإنترنت، ولا يحتاج إلى صلاحيات مسؤول. كما أنه لا يرسل طلبات شبكة تلقائية، ولا يستخدم القياس عن بُعد، ولا يرسل تقارير أعطال، ولا يسجل أي شيء عن بُعد، ولا يجمع البيانات.

يستخدم UnfocusMute واجهات Core Audio في Windows فقط لاكتشاف الجلسات الصوتية والتحكم في كتم الصوت. ولا يحقن شيفرة في التطبيقات المستهدفة، ولا يقرأ ذاكرتها، ولا يعترض المدخلات الموجّهة إليها.

<details>
<summary><strong>المعلومات التي تُحفظ</strong></summary>

يحفظ UnfocusMute فقط الإعدادات اللازمة لعمله في <code dir="ltr">%APPDATA%\UnfocusMute\config.json</code>.

- أسماء العمليات المسجّلة وترتيب ظهورها في القائمة
- معرّفات العمليات (PID) التي تسجّلها يدويًا
- ما إذا كان UnfocusMute قد كتم صوت كل تطبيق مسجّل
- الملاحظات التي تكتبها
- اللغة والإعدادات المختارة
- موضع النافذة وحجمها

لكن إذا فعّلت التشغيل التلقائي عند تسجيل الدخول إلى Windows، فسيُحفظ مسار الملف التنفيذي الحالي أيضًا في قيمة `UnfocusMute` ضمن <code dir="ltr">HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run</code>.

لا يحفظ UnfocusMute سوى المعلومات المذكورة أعلاه، ولا يرسلها إلى خارج جهازك.

</details>

<details>
<summary><strong>إزالة UnfocusMute بالكامل</strong></summary>

1. إذا فعّلت `التشغيل تلقائيًا عند تسجيل الدخول إلى Windows`، فأوقفه أولًا من `الإعدادات`.
2. انقر بزر الماوس الأيمن على أيقونة علبة النظام واختر `إنهاء`.
3. احذف مجلدي <code dir="ltr">UnfocusMute-windows-x64</code> و<code dir="ltr">%APPDATA%\UnfocusMute</code>.

إذا حذفت الملف التنفيذي بالفعل ولم يعد بإمكانك إيقاف التشغيل التلقائي، فاحذف قيمة `UnfocusMute` من <code dir="ltr">HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run</code>.

</details>

<br>

## الشفافية والتحقق من ملفات الإصدار

صُمم UnfocusMute ليُستخدم بأمان في البيئات المعتادة، لذلك لا يحتاج معظم المستخدمين إلى تنفيذ خطوات التحقق أدناه بشكل منفصل.

لكن إذا كنت تفضّل التحقّق بنفسك عوضًا عن الاكتفاء بالثقة بالمطوّر أو كنت تولي أمن سلسلة توريد البرمجيات أهمية خاصة، فيمكنك استخدام هذه الخطوات المنشورة للتحقق من مصدر الملفات التي نزّلتها وسلامتها.

### لماذا يلزم تحقق منفصل

حتى لو راجعت الكود المصدري للمستودع بنفسك ووجدته آمنًا، فلا يمكنك الجزم بأن الملفات المنشورة في إصدار GitHub قد بُنيت فعلًا من ذلك المصدر. فإذا تم اختراق حساب المطور أو أسيء استخدام صلاحيات نشر الإصدارات، فقد تُوزع ملفات لا علاقة لها بالكود المصدري المنشور.

يمكنك مقارنة بصمة SHA-256 للملف المنزّل بالقيمة المنشورة للتحقّق من تطابقهما، لكن هذه المقارنة لا تثبت أيّ شيفرة مصدرية استُخدمت لبناء الملف ولا في أيّ بيئة بُني.

وللتعامل بشفافية مع مخاطر سلسلة التوريد هذه، يوضّح UnfocusMute كيفية التحقق مباشرة من أن ملف إصدار GitHub هو ناتج بناء رسمي أنشأته GitHub Actions من نسخة المصدر التي يشير إليها وسم ذلك الإصدار.

<details>
<summary><strong>عرض خطوات التحقق من ملفات الإصدار</strong></summary>

### التحقق من مصدر البناء

استخدم ملف <code dir="ltr">UnfocusMute-windows-x64.zip</code> كما نزّلته من صفحة الإصدار. ثبّت [GitHub CLI](https://cli.github.com/)، ثم افتح PowerShell في المجلد الذي حفظت فيه الملف. إذا طُلب منك تسجيل الدخول، فشغّل الأمر <code dir="ltr">gh auth login</code>.

اكتب الوسم الظاهر في صفحة الإصدار مكان <code dir="ltr">vX.Y.Z</code>، ثم شغّل الأوامر التالية. تجلب أداة GitHub CLI من GitHub سجلّ البناء الموقّع لهذه الحزمة (إثبات المنشأ وفق معيار SLSA).

<pre dir="ltr"><code>$version = "vX.Y.Z"
$sourceRef = "refs/tags/$version"
$workflow = "ilsd7/UnfocusMute/.github/workflows/release.yml"

gh attestation verify .\UnfocusMute-windows-x64.zip `
  -R ilsd7/UnfocusMute `
  --source-ref $sourceRef `
  --signer-workflow $workflow `
  --deny-self-hosted-runners</code></pre>

تقارن أداة GitHub CLI بصمة SHA-256 للملف المضغوط بالقيمة المسجّلة، وتتحقق من أن سير عمل الإصدار الخاص بالوسم المحدد وقّع إثبات المنشأ على مشغّل تستضيفه GitHub. إذا نجح التحقق، فهذا يؤكد أنك نزّلت الحزمة الرسمية التي أنشأتها GitHub Actions من الشيفرة المصدرية المنشورة لذلك الإصدار. وإذا كنت تثق بهذه الشيفرة وبطريقة بناء الحزمة، فيمكنك استخدامها باطمئنان.

### مقارنة المجموع الاختباري (اختياري)

نزّل أيضًا ملف <code dir="ltr">UnfocusMute-windows-x64.zip.sha256</code> من صفحة الإصدار نفسها واحفظه بجوار الملف المضغوط. تحسب الأوامر التالية بصمة SHA-256 للملف المضغوط وتقارنها بالقيمة المدونة في ملف التحقق.

<pre dir="ltr"><code>$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "فشل التحقق من SHA-256."
}

"تم التحقق من SHA-256: $actualHash"</code></pre>

</details>

<br>

## البناء من المصدر

هدف الإصدار الموصى به هو <code dir="ltr">x86_64-pc-windows-msvc</code>. افتح PowerShell 7 في المجلد الجذر للمستودع وشغّل الأوامر التالية.

الأدوات المطلوبة:

- إصدار Rust المحدد في ملف <a href="../rust-toolchain.toml"><code dir="ltr">rust-toolchain.toml</code></a>
- أدوات بناء <span dir="ltr">Microsoft C++ (MSVC)</span> لكل من <span dir="ltr">x64</span> و<span dir="ltr">x86</span>
- حزمة <span dir="ltr">Windows 10 SDK</span> (الإصدار 1703 أو أحدث) أو <span dir="ltr">Windows 11 SDK</span>

<details>
<summary>عرض أوامر البناء وإنشاء الحزمة</summary>

إذا كنت تستخدم rustup ولم يكن هدف <span dir="ltr">x64 MSVC</span> مثبّتًا، فأضفه بالأمر <code dir="ltr">rustup target add x86_64-pc-windows-msvc</code>.

**بناء الملف التنفيذي فقط**

<pre dir="ltr"><code>cargo build --release --target x86_64-pc-windows-msvc --locked</code></pre>

الملف التنفيذي:

<pre dir="ltr"><code>target\x86_64-pc-windows-msvc\release\unfocusmute.exe</code></pre>

**إنشاء ملف ZIP للتوزيع**

يبني البرنامج النصي التالي الملف التنفيذي وينشئ ملف ZIP في خطوة واحدة. لتقليل حجم الملف التنفيذي لمعمارية <span dir="ltr">x64</span>، شغّل أولًا <code dir="ltr">rustup component add rust-src</code>. يتيح ذلك للبرنامج النصي تحسين مكتبة Rust القياسية أيضًا باستخدام خيارات بناء تجريبية.

<pre dir="ltr"><code>pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1</code></pre>

ينشئ البرنامج النصي ملف <code dir="ltr">dist\UnfocusMute-windows-x64.zip</code> وملف التحقق <code dir="ltr">dist\UnfocusMute-windows-x64.zip.sha256</code> الذي يحتوي على بصمة <span dir="ltr">SHA-256</span>. يضم ملف ZIP الملفات <code dir="ltr">UnfocusMute-v&lt;version&gt;.exe</code> و<code dir="ltr">LICENSE</code> و<code dir="ltr">THIRD_PARTY_NOTICES.md</code>.

**تحديث إشعارات تراخيص الجهات الخارجية**

لا تحتاج إلى <code dir="ltr">cargo-about</code> إلا لتحديث ملف <code dir="ltr">THIRD_PARTY_NOTICES.md</code>.

<pre dir="ltr"><code>cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md</code></pre>

</details>

<br>

## الترخيص

Apache License 2.0. راجع [LICENSE](../LICENSE) للتفاصيل.

راجع [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) لإشعارات تراخيص حزم Rust الخارجية.

</div>
