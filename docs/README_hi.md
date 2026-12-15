<img align="left" src="../assets/app-icon.svg" width="160" height="160" alt="">

<div>
  <summary><h1>UnfocusMute</h1></summary>
  <p>चुने हुए गेम और ऐप से दूसरी विंडो में जाते ही उनकी आवाज़ अपने-आप बंद हो जाती है।<br>
  वापस आने पर आवाज़ फिर चालू हो जाती है।</p>
</div>

<br clear="left">

<div align="center">
  <p>
    <a href="../README.md"><img src="https://img.shields.io/badge/English-485665?style=flat" alt="English"></a>
    <a href="README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-485665?style=flat" alt="한국어"></a>
    <a href="README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-485665?style=flat" alt="日本語"></a>
    <a href="README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-485665?style=flat" alt="简体中文"></a>
    <a href="README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-485665?style=flat" alt="Español"></a>
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-2563a1?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip डाउनलोड करें"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Windows x64 के लिए नवीनतम ZIP फ़ाइल डाउनलोड करें"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="नवीनतम रिलीज़"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 लाइसेंस"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_hi.png" width="600" alt="UnfocusMute मुख्य विंडो">
  </p>
</div>

---

<br>

## UnfocusMute क्या है?

UnfocusMute एक हल्का Windows ट्रे ऐप है। चुने हुए गेम या ऐप के बैकग्राउंड में जाते ही यह उसकी आवाज़ अपने-आप बंद कर देता है और आपके लौटने पर आवाज़ फिर चालू कर देता है।

अगर किसी गेम में बैकग्राउंड में आवाज़ बंद करने का विकल्प नहीं है, तो यह सुविधा खास तौर पर तब काम आती है जब आप गेम को चालू रखकर `Alt`+`Tab` से किसी दूसरे काम पर जाते हैं। गेम के अलावा, आप इसे ब्राउज़र समेत किसी भी दूसरे ऐप के साथ इस्तेमाल कर सकते हैं।

UnfocusMute एक नेटिव Windows ऐप है जिसे Rust में लिखा गया है। इसकी `.exe` फ़ाइल लगभग 500 KB की है। आप इसे बिना इंस्टॉल किए सीधे चला सकते हैं। अलग से कोई रनटाइम इंस्टॉल करने की भी ज़रूरत नहीं है।

<br>

## डाउनलोड

यह Windows 10 (संस्करण 1703 या बाद का) और Windows 11 पर चलता है।

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip डाउनलोड करें"><img src="images/download-windows-x64-hi.svg" alt="Windows (x64) के लिए डाउनलोड करें"></a>

डाउनलोड की गई ZIP फ़ाइल को अनज़िप करें और `UnfocusMute-windows-x64` फ़ोल्डर अपनी पसंद की जगह पर ले जाएँ।<br>
फिर उस फ़ोल्डर की `.exe` फ़ाइल चलाएँ (उदाहरण के लिए, `UnfocusMute-v2.0.0.exe`)।

> **नोट:** कोड साइनिंग महँगी है, इसलिए Windows की `.exe` फ़ाइल पर डिजिटल हस्ताक्षर नहीं हैं। इस वजह से पहली बार फ़ाइल चलाने पर SmartScreen या “अज्ञात प्रकाशक” की चेतावनी दिख सकती है। फ़ाइल के स्रोत और उसकी अखंडता की जाँच के लिए [पारदर्शिता और रिलीज़ फ़ाइलों का सत्यापन](#पारदर्शिता-और-रिलीज़-फ़ाइलों-का-सत्यापन) देखें।

<br>

## उपयोग

1. UnfocusMute चलाएँ।
2. जिस गेम या ऐप को रजिस्टर करना है, उसे खोलें और उसमें ऑडियो चलाएँ ताकि वह `ऑडियो वाले ऐप्स` की सूची में दिखाई दे।
3. UnfocusMute पर लौटें, सूची से ऐप चुनें या उसकी फ़ाइल का नाम लिखें, फिर `रजिस्टर करें` दबाएँ।

अब सब तैयार है!

> **ऐप सूची में नहीं दिख रहा?** चल रहे सभी ऐप देखने के लिए `ऑडियो वाले ऐप्स` की जगह `सभी ऐप्स` चुनें।<br>
> अगर आपको ऐप की फ़ाइल का नाम नहीं पता, तो [उसे ढूँढने का तरीका देखें](#ऐप-की-फ़ाइल-का-नाम-कैसे-देखें)।

### ऐप की फ़ाइल का नाम कैसे देखें

1. जिस गेम या ऐप को रजिस्टर करना है, उसे शुरू करें और फिर Windows का कार्य प्रबंधक खोलें।
2. `प्रक्रियाएँ` में सूची को `CPU` उपयोग के घटते क्रम में लगाएँ, फिर उस ऐप पर राइट-क्लिक करके `गुण` चुनें।
3. गुण विंडो में एक्सटेंशन सहित फ़ाइल का नाम देखें, जैसे `game.exe`।

### टिप्स

- अगर सिर्फ़ फ़ाइल के नाम से ऐप्स में फ़र्क करना मुश्किल हो, तो अपने लिए एक नोट लिख लें! रजिस्टर किए गए ऐप्स की सूची में आप मनचाहे ऐप पर डबल-क्लिक कर सकते हैं या उस पर राइट-क्लिक करके `नोट संपादित करें` चुन सकते हैं।
- आप `Tab`, तीर वाली कुंजियों और `Enter` की मदद से माउस के बिना भी ऐप का इस्तेमाल कर सकते हैं।
- आप रजिस्टर किए गए ऐप्स को खींचकर उनका क्रम बदल सकते हैं। सूची में कोई ऐप चुना हो, तो `Ctrl+↑` या `Ctrl+↓` दबाने पर वह एक स्थान ऊपर या नीचे चला जाता है।
- अलग-अलग ऐप चुनने के लिए `Ctrl` दबाकर क्लिक करें। सूची में लगातार कई ऐप चुनने के लिए पहले ऐप पर क्लिक करें, फिर `Shift` दबाकर आखिरी ऐप पर क्लिक करें।
- अगर आप किसी ऐप को खुद म्यूट करते हैं, तो UnfocusMute उसे म्यूट ही रखता है। Windows के `वॉल्यूम मिक्सर` में किसी ऐप के ऑडियो सेशन अलग-अलग दिखें तो सिर्फ़ मनचाहा सेशन सुनने के लिए निगरानी रोकें, बाकी सेशन म्यूट करें और फिर निगरानी शुरू करें।

<br>

## समस्या निवारण

**ऐप की आवाज़ सुनाई नहीं दे रही:** अगर UnfocusMute अचानक बंद हो जाए, तो ऐप म्यूट रह सकता है। Windows का `वॉल्यूम मिक्सर` खोलें और उस ऐप का म्यूट हटाएँ।

**अगर मुख्य विंडो में सबसे ऊपर कोई त्रुटि संदेश दिखे**, तो उस पर क्लिक करके त्रुटि का विवरण और निदान संबंधी जानकारी देख सकते हैं।

समस्या बनी रहे, तो [GitHub पर इश्यू खोलकर](https://github.com/ilsd7/UnfocusMute/issues/new/choose) हमें बताएँ।

अगर आपको सुरक्षा में किसी खामी का संदेह हो, तो उसका विवरण सार्वजनिक इश्यू में न लिखें। निजी तौर पर रिपोर्ट करने का तरीका [SECURITY.md](../SECURITY.md) में देखें।

<br>

## जानने लायक बातें

**एंटी-चीट संगतता:** UnfocusMute सक्रिय विंडो की जानकारी Windows से लेता है और Core Audio के ज़रिए आवाज़ म्यूट या अनम्यूट करता है। यह गेम की प्रक्रिया से बाहर काम करता है, इसलिए हमें उम्मीद है कि यह ज़्यादातर एंटी-चीट सिस्टम के साथ चलेगा, लेकिन हर गेम के लिए इसकी गारंटी नहीं है।

**PID से रजिस्ट्रेशन:** डिफ़ॉल्ट रूप से ऐप का रजिस्ट्रेशन एक ही फ़ाइल नाम वाली सभी प्रक्रियाओं पर लागू होता है। उनमें से सिर्फ़ एक को म्यूट करने के लिए `PID` चालू करें और सूची से वह प्रक्रिया चुनें। अगर ऐप दोबारा खोलने पर PID बदल जाए, तो नया PID रजिस्टर करना होगा।

Windows में ऑडियो सेशन और सामने की विंडो के PID अलग हो सकते हैं। इसलिए सिर्फ PID से हमेशा पता नहीं चलता कि आवाज़ किस विंडो से आ रही है। अगर आप उसी फ़ाइल नाम वाली किसी दूसरी प्रक्रिया की विंडो पर जाते हैं, तो UnfocusMute मानता है कि आप रजिस्टर किए गए ऐप में लौट आए हैं और उसकी आवाज़ फिर चालू कर देता है। उसी `.exe` फ़ाइल से खुली दूसरी विंडो इस्तेमाल करते हुए आप किसी एक PID को लगातार म्यूट नहीं रख सकते। किसी दूसरे ऐप में काम करते समय आप सिर्फ रजिस्टर किए गए PID को म्यूट करके बाकी की आवाज़ सुनते रह सकते हैं।

<br>

## सेटिंग्स फ़ाइल

अगर सेटिंग्स फ़ाइल सीधे देखनी या उसका बैकअप लेना हो, तो सेटिंग्स स्क्रीन में `सेटिंग्स फ़ोल्डर खोलें` बटन पर क्लिक करें। फ़ाइल एक्सप्लोरर में वही `%APPDATA%\UnfocusMute` फ़ोल्डर खुल जाएगा जहाँ सेटिंग्स सहेजी जाती हैं।

आप `config.json` को सीधे संपादित भी कर सकते हैं। जब UnfocusMute किसी खराब सेटिंग्स फ़ाइल को अपने आप ठीक करता है, तो पहले मूल फ़ाइल की एक कॉपी `config.invalid-<timestamp>.json` नाम से सहेजता है। फिर वह मौजूदा या डिफ़ॉल्ट सेटिंग्स से नई फ़ाइल बनाता है।

<br>

## सुरक्षा और गोपनीयता

UnfocusMute पूरी तरह स्थानीय रूप से काम करने वाला ऐप है। इंटरनेट कनेक्शन न होने पर भी यह सामान्य रूप से चलता है और इसे एडमिन अधिकारों की ज़रूरत नहीं होती। यह अपने आप नेटवर्क अनुरोध नहीं करता, टेलीमेट्री इस्तेमाल नहीं करता, क्रैश रिपोर्ट नहीं भेजता, रिमोट लॉगिंग नहीं करता और डेटा इकट्ठा नहीं करता।

ऑडियो सेशन का पता लगाने और आवाज़ म्यूट या अनम्यूट करने के लिए UnfocusMute सिर्फ़ Windows Core Audio API का इस्तेमाल करता है। यह न तो चुने गए ऐप्स में कोड इंजेक्ट करता है, न उनकी मेमोरी पढ़ता है और न ही उन्हें भेजे जाने वाले इनपुट को इंटरसेप्ट करता है।

<details>
<summary><strong>सहेजी जाने वाली जानकारी</strong></summary>

UnfocusMute काम करने के लिए ज़रूरी सेटिंग्स ही `%APPDATA%\UnfocusMute\config.json` में सहेजता है।

- रजिस्टर की गई प्रक्रियाओं के नाम और सूची में उनका क्रम
- सीधे रजिस्टर किए गए PID
- हर रजिस्टर किए गए ऐप को UnfocusMute ने म्यूट किया है या नहीं
- आपके लिखे नोट
- चुनी हुई भाषा और सेटिंग्स
- विंडो की स्थिति और आकार

अगर आप Windows में साइन इन करते ही ऐप को अपने आप शुरू करने का विकल्प चुनते हैं, तो मौजूदा `.exe` फ़ाइल का पथ भी `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` के `UnfocusMute` मान में सहेजा जाता है।

UnfocusMute सिर्फ़ ऊपर दी गई जानकारी सहेजता है। यह जानकारी आपके डिवाइस पर ही रहती है।

</details>

<details>
<summary><strong>UnfocusMute को पूरी तरह हटाएँ</strong></summary>

1. अगर `Windows में साइन इन करने पर अपने आप शुरू करें` चालू किया था, तो पहले `सेटिंग्स` में इसे बंद करें।
2. ट्रे आइकन पर राइट-क्लिक करें और `बाहर निकलें` चुनें।
3. `UnfocusMute-windows-x64` और `%APPDATA%\UnfocusMute` फ़ोल्डर हटा दें।

अगर `.exe` फ़ाइल पहले ही हटा चुके हैं और ऑटो-स्टार्ट बंद नहीं कर सकते, तो `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` से `UnfocusMute` मान हटाएँ।

</details>

<br>

## पारदर्शिता और रिलीज़ फ़ाइलों का सत्यापन

UnfocusMute को सामान्य परिवेश में सुरक्षित रूप से इस्तेमाल करने के लिए बनाया गया है, इसलिए अधिकांश उपयोगकर्ताओं को नीचे दिए गए सत्यापन चरण अलग से करने की ज़रूरत नहीं है।

लेकिन अगर आप सिर्फ़ डेवलपर पर भरोसा करने के बजाय खुद जाँच करना चाहते हैं या सॉफ़्टवेयर की सप्लाई चेन की सुरक्षा को खास महत्व देते हैं, तो इस सार्वजनिक प्रक्रिया से डाउनलोड की गई फ़ाइलों के स्रोत और अखंडता की जाँच कर सकते हैं।

### अलग सत्यापन क्यों आवश्यक है

रिपॉज़िटरी के स्रोत कोड की स्वयं समीक्षा करके उसे सुरक्षित मान लेने के बाद भी यह तय नहीं किया जा सकता कि GitHub रिलीज़ में प्रकाशित फ़ाइलें वास्तव में उसी स्रोत से बनाई गई हैं। डेवलपर का खाता हैक होने या रिलीज़ अनुमतियों के दुरुपयोग की स्थिति में प्रकाशित स्रोत कोड से असंबंधित फ़ाइलें वितरित की जा सकती हैं।

SHA-256 हैश की तुलना से यह पुष्टि हो सकती है कि डाउनलोड की गई फ़ाइल प्रकाशित चेकसम से मेल खाती है, लेकिन यह साबित नहीं होता कि फ़ाइल किस स्रोत कोड और बिल्ड परिवेश से बनी है।

इन सप्लाई-चेन जोखिमों को पारदर्शी ढंग से संभालने के लिए UnfocusMute यह जाँचने का तरीका प्रकाशित करता है कि GitHub रिलीज़ की फ़ाइल उस रिलीज़ टैग से जुड़े कमिट से GitHub Actions द्वारा बनाया गया आधिकारिक बिल्ड आर्टिफ़ैक्ट है।

<details>
<summary><strong>रिलीज़ फ़ाइल सत्यापन के चरण देखें</strong></summary>

### बिल्ड का स्रोत सत्यापित करें

सत्यापन के लिए रिलीज़ पेज से डाउनलोड की गई `UnfocusMute-windows-x64.zip` फ़ाइल का सीधे इस्तेमाल करें। [GitHub CLI](https://cli.github.com/) इंस्टॉल करें और उस फ़ोल्डर में PowerShell खोलें जहाँ आपने फ़ाइल सहेजी है। अगर साइन इन करने के लिए कहा जाए, तो `gh auth login` चलाएँ।

नीचे दिए गए कमांड में `vX.Y.Z` की जगह रिलीज़ पेज पर दिखाया गया टैग लिखें, फिर उन्हें चलाएँ। GitHub CLI इस पैकेज का हस्ताक्षरित बिल्ड रिकॉर्ड (बिल्ड के स्रोत का SLSA प्रमाण) GitHub से प्राप्त करता है।

```powershell
$version = "vX.Y.Z"
$sourceRef = "refs/tags/$version"
$workflow = "ilsd7/UnfocusMute/.github/workflows/release.yml"

gh attestation verify .\UnfocusMute-windows-x64.zip `
  -R ilsd7/UnfocusMute `
  --source-ref $sourceRef `
  --signer-workflow $workflow `
  --deny-self-hosted-runners
```

GitHub CLI डाउनलोड की गई फ़ाइल के SHA-256 हैश का मिलान रिकॉर्ड में दर्ज मान से करता है। यह भी जाँचता है कि इस प्रमाण पर चुने हुए टैग के रिलीज़ वर्कफ़्लो ने हस्ताक्षर किए हैं और इसके लिए GitHub पर होस्ट किए गए रनर का इस्तेमाल हुआ है। सत्यापन सफल होने पर आप जान सकते हैं कि यह उस संस्करण के सार्वजनिक सोर्स कोड से GitHub Actions पर बना आधिकारिक रिलीज़ पैकेज है। अगर आपको उस कोड और बिल्ड प्रक्रिया पर भरोसा है, तो आप इस पैकेज को निश्चिंत होकर इस्तेमाल कर सकते हैं।

### चेकसम का मिलान करें (वैकल्पिक)

उसी रिलीज़ पेज से `UnfocusMute-windows-x64.zip.sha256` भी डाउनलोड करें और उसे ZIP फ़ाइल के साथ उसी फ़ोल्डर में सहेजें। नीचे दिए गए कमांड ZIP फ़ाइल का SHA-256 हैश निकालकर उसे चेकसम फ़ाइल में दर्ज मान से मिलाते हैं।

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "SHA-256 सत्यापन विफल हुआ।"
}

"SHA-256 सत्यापित: $actualHash"
```

</details>

<br>

## सोर्स से बिल्ड करें

अनुशंसित रिलीज़ लक्ष्य `x86_64-pc-windows-msvc` है। रिपॉज़िटरी के रूट फ़ोल्डर में PowerShell 7 खोलें और नीचे दिए गए कमांड चलाएँ।

ज़रूरी टूल:

- Rust ([`rust-toolchain.toml`](../rust-toolchain.toml) में दिया गया संस्करण)
- x64/x86 के लिए Microsoft C++ बिल्ड टूल्स (MSVC)
- Windows 10 SDK (संस्करण 1703 या उसके बाद का) या Windows 11 SDK

<details>
<summary>बिल्ड और पैकेजिंग कमांड देखें</summary>

अगर आप rustup का इस्तेमाल करते हैं और x64 MSVC टार्गेट इंस्टॉल नहीं है, तो `rustup target add x86_64-pc-windows-msvc` चलाएँ।

**सिर्फ़ `.exe` फ़ाइल बनाएँ**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

`.exe` फ़ाइल:

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**वितरण के लिए ZIP फ़ाइल बनाएँ**

नीचे दी गई स्क्रिप्ट एक ही बार में `.exe` और ZIP फ़ाइलें बनाती है। x64 की `.exe` फ़ाइल का आकार कम करने के लिए पहले `rustup component add rust-src` चलाएँ। इससे स्क्रिप्ट प्रयोगात्मक बिल्ड विकल्पों की मदद से Rust की स्टैंडर्ड लाइब्रेरी को भी ऑप्टिमाइज़ कर सकती है।

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

स्क्रिप्ट `dist\UnfocusMute-windows-x64.zip` और उसकी SHA-256 चेकसम फ़ाइल `dist\UnfocusMute-windows-x64.zip.sha256` बनाती है। ZIP फ़ाइल में `UnfocusMute-v<version>.exe`, `LICENSE` और `THIRD_PARTY_NOTICES.md` होते हैं।

**थर्ड-पार्टी लाइसेंस नोटिस अपडेट करें**

`cargo-about` की ज़रूरत सिर्फ़ `THIRD_PARTY_NOTICES.md` को अपडेट करने के लिए होती है।

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## लाइसेंस

Apache License 2.0। जानकारी के लिए [LICENSE](../LICENSE) देखें।

तीसरे पक्ष के Rust crate लाइसेंस नोटिस के लिए [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) देखें।
