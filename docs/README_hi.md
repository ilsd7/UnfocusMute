<div align="center">
  <img src="images/app-icon.png" width="128" height="128" alt="">
  <h1>UnfocusMute</h1>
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
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip डाउनलोड करें"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Windows x64 के लिए नवीनतम ZIP फ़ाइल डाउनलोड करें"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="नवीनतम रिलीज़"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 लाइसेंस"></a>
  </p>

  <br>
  <p>चुने हुए गेम और ऐप से दूसरी विंडो में जाते ही उनकी आवाज़ अपने-आप बंद हो जाती है। वापस आने पर आवाज़ फिर चालू हो जाती है।</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_hi.png" width="700" alt="UnfocusMute मुख्य विंडो">
  </p>
</div>

---

<br>

### UnfocusMute क्या है?

UnfocusMute एक हल्का Windows ट्रे ऐप है। चुने हुए गेम या ऐप के बैकग्राउंड में जाते ही यह उसकी आवाज़ अपने-आप बंद कर देता है और आपके लौटने पर आवाज़ फिर चालू कर देता है।

कुछ गेम में बैकग्राउंड में जाते ही आवाज़ अपने-आप बंद करने का विकल्प नहीं होता। ऐसे गेम को चालू छोड़कर `Alt`+`Tab` से दूसरी विंडो में जाते समय यह सुविधा खास तौर पर काम आती है। आप इसे ब्राउज़र जैसे दूसरे ऐप्स के साथ भी इस्तेमाल कर सकते हैं।

यह Rust में लिखा गया एक नेटिव Windows ऐप है। इसकी `.exe` फ़ाइल लगभग 500 KB की है। आप इसे बिना इंस्टॉल किए सीधे चला सकते हैं। इसके लिए किसी अलग रनटाइम की ज़रूरत नहीं है।

<br>

## डाउनलोड

यह Windows 10 (संस्करण 1703 या बाद का) और Windows 11 पर चलता है।

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip डाउनलोड करें"><img src="images/download-windows-x64-hi.svg" alt="Windows (x64) के लिए डाउनलोड करें"></a>

डाउनलोड की गई ZIP फ़ाइल को अनज़िप करें और `UnfocusMute-windows-x64` फ़ोल्डर अपनी पसंद की जगह पर ले जाएँ।<br>
फिर उस फ़ोल्डर की `.exe` फ़ाइल चलाएँ (उदाहरण के लिए, `UnfocusMute-v2.0.1.exe`)।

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

- खोज बॉक्स में फ़ाइल के नाम का सुझाव दिखे, तो `Tab` या `Enter` दबाएँ। फ़ाइल का नाम अपने आप पूरा हो जाएगा।
- रजिस्टर किए गए ऐप्स की सूची में राइट-क्लिक मेन्यू से आप सिर्फ़ चुने हुए ऐप्स की निगरानी पॉज़ कर सकते हैं या फिर से शुरू कर सकते हैं।
- आप `Tab`, तीर वाली कुंजियों (`←` `↑` `↓` `→`), `Enter` और `Esc` की मदद से माउस के बिना भी UnfocusMute का इस्तेमाल कर सकते हैं।
- रजिस्टर किए गए ऐप्स को खींचकर उनका क्रम बदल सकते हैं। `Ctrl+↑` या `Ctrl+↓` दबाने पर चुना हुआ ऐप एक स्थान ऊपर या नीचे चला जाता है।
- अलग-अलग ऐप चुनने के लिए `Ctrl` दबाकर क्लिक करें। सूची में लगातार कई ऐप चुनने के लिए पहले ऐप पर क्लिक करें, फिर `Shift` दबाकर आखिरी ऐप पर क्लिक करें।
- नोट लिखने के लिए रजिस्टर किए गए ऐप्स की सूची में किसी ऐप पर डबल-क्लिक करें या उस पर राइट-क्लिक करके `नोट संपादित करें` चुनें।
- अगर आप किसी ऐप को खुद म्यूट करते हैं, तो UnfocusMute उसे म्यूट ही रखता है। इस तरह, अगर किसी ऐप के कई ऑडियो सेशन हैं, तो आप सिर्फ़ अपनी पसंद के सेशन की आवाज़ सुन सकते हैं। पहले निगरानी पॉज़ करें, फिर Windows के `वॉल्यूम मिक्सर` में उस ऐप के बाकी सेशन म्यूट करें और निगरानी फिर से शुरू करें।

<br>

## समस्या निवारण

**ऐप की आवाज़ सुनाई नहीं दे रही:** अगर UnfocusMute अचानक बंद हो जाए, तो ऐप म्यूट रह सकता है। Windows का `वॉल्यूम मिक्सर` खोलें और उस ऐप का म्यूट हटाएँ।

**अगर मुख्य विंडो में सबसे ऊपर कोई त्रुटि संदेश दिखे**, तो उस पर क्लिक करके त्रुटि का विवरण और निदान संबंधी जानकारी देख सकते हैं।

समस्या बनी रहे, तो [GitHub पर इश्यू खोलें](https://github.com/ilsd7/UnfocusMute/issues/new/choose)।

अगर आपको सुरक्षा में किसी खामी का संदेह हो, तो उसका विवरण सार्वजनिक इश्यू में न लिखें। निजी तौर पर रिपोर्ट करने का तरीका [SECURITY.md](../SECURITY.md) में देखें।

<br>

## जानने लायक बातें

**एंटी-चीट संगतता:** UnfocusMute सक्रिय विंडो की जानकारी Windows से लेता है और Core Audio के ज़रिए आवाज़ म्यूट या अनम्यूट करता है। यह गेम की प्रक्रिया से बाहर काम करता है, इसलिए इसके ज़्यादातर एंटी-चीट सिस्टम के साथ काम करने की उम्मीद है। हालाँकि, हर गेम के लिए इसकी गारंटी नहीं है।

<details>
<summary><strong>PID से रजिस्ट्रेशन</strong></summary>

डिफ़ॉल्ट रूप से ऐप का रजिस्ट्रेशन एक ही फ़ाइल नाम वाली सभी प्रक्रियाओं पर लागू होता है। उनमें से सिर्फ़ एक को म्यूट करने के लिए `PID` चालू करें और सूची से वह प्रक्रिया चुनें। अगर ऐप दोबारा खोलने पर PID बदल जाए, तो नया PID रजिस्टर करना होगा।

Windows में ऑडियो सेशन और सामने की विंडो के PID अलग-अलग हो सकते हैं। इसलिए सिर्फ़ PID से यह पता लगाना हमेशा संभव नहीं होता कि आवाज़ किस विंडो से आ रही है। अगर आप उसी फ़ाइल नाम वाली किसी दूसरी प्रक्रिया की विंडो पर जाते हैं, तो UnfocusMute मानता है कि आप रजिस्टर किए गए ऐप में लौट आए हैं और उसकी आवाज़ फिर चालू कर देता है।

इसलिए उसी `.exe` फ़ाइल से खुली दूसरी विंडो का इस्तेमाल करते समय आप किसी एक प्रक्रिया को म्यूट नहीं रख सकते। लेकिन किसी दूसरे ऐप में काम करते समय आप सिर्फ़ उस प्रक्रिया को म्यूट कर सकते हैं जिसे आपने PID से रजिस्टर किया है। बाकी प्रक्रियाओं की आवाज़ सुनाई देती रहेगी।

</details>

<br>

## सेटिंग्स फ़ाइल

अगर सेटिंग्स फ़ाइल सीधे देखनी या उसका बैकअप लेना हो, तो सेटिंग्स स्क्रीन में `सेटिंग्स फ़ोल्डर खोलें` बटन पर क्लिक करें। फ़ाइल एक्सप्लोरर में वही `%APPDATA%\UnfocusMute` फ़ोल्डर खुल जाएगा जहाँ सेटिंग्स सहेजी जाती हैं।

आप `config.json` को सीधे संपादित भी कर सकते हैं। जब UnfocusMute किसी खराब सेटिंग्स फ़ाइल को अपने आप ठीक करता है, तो पहले मूल फ़ाइल की एक कॉपी `config.invalid-<timestamp>.json` नाम से सहेजता है। फिर वह मौजूदा या डिफ़ॉल्ट सेटिंग्स से नई फ़ाइल बनाता है।

<br>

## सुरक्षा और गोपनीयता

UnfocusMute पूरी तरह स्थानीय रूप से काम करने वाला ऐप है। इंटरनेट कनेक्शन न होने पर भी यह सामान्य रूप से चलता है और इसे एडमिन अधिकारों की ज़रूरत नहीं होती। यह अपने आप नेटवर्क अनुरोध नहीं करता, टेलीमेट्री इस्तेमाल नहीं करता, क्रैश रिपोर्ट नहीं भेजता, रिमोट लॉगिंग नहीं करता और डेटा इकट्ठा नहीं करता।

ऑडियो सेशन का पता लगाने और आवाज़ म्यूट या अनम्यूट करने के लिए यह ऐप सिर्फ़ Windows Core Audio API का इस्तेमाल करता है। यह न तो चुने गए ऐप्स में कोड इंजेक्ट करता है, न उनकी मेमोरी पढ़ता है और न ही उन्हें भेजे जाने वाले इनपुट को इंटरसेप्ट करता है।

<details>
<summary><strong>सहेजी जाने वाली जानकारी</strong></summary>

UnfocusMute काम करने के लिए ज़रूरी सेटिंग्स ही `%APPDATA%\UnfocusMute\config.json` में सहेजता है।

- रजिस्टर की गई प्रक्रियाओं की फ़ाइलों के नाम और सूची में उनका क्रम
- सीधे रजिस्टर किए गए PID
- हर रजिस्टर किए गए ऐप की निगरानी चालू है या नहीं
- हर रजिस्टर किए गए ऐप को UnfocusMute ने म्यूट किया है या नहीं
- आपके लिखे नोट
- भाषा, थीम, स्टार्टअप के विकल्प और ऐप की अन्य सेटिंग्स
- विंडो की स्थिति और आकार

अगर आप `Windows में साइन इन करने पर अपने आप शुरू करें` चालू करते हैं, तो `.exe` फ़ाइल का पथ `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` के `UnfocusMute` मान में सहेजा जाता है। अगर `ट्रे में शुरू करें` भी चालू है, तो स्टार्टअप कमांड में `--minimized` जुड़ जाता है।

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

मेरे लिए पारदर्शिता और निजता दोनों अहम हैं। इसलिए मैंने यहाँ बताया है कि आप खुद कैसे जाँच सकते हैं कि मेरी ओर से जारी फ़ाइलें कहाँ से आई हैं और उनमें कोई बदलाव तो नहीं हुआ है।

यह जाँच वैकल्पिक है, लेकिन इसकी अहमियत समझने से दूसरे ओपन सोर्स प्रोग्राम डाउनलोड करते समय भी मदद मिलती है।

### रिलीज़ की फ़ाइलों की जाँच क्यों करें?

सार्वजनिक सोर्स कोड सुरक्षित होने का मतलब यह नहीं है कि GitHub रिलीज़ में दी गई फ़ाइलें भी सुरक्षित हैं। कोई हमलावर डेवलपर के खाते पर कब्ज़ा करके मैलवेयर अपलोड कर सकता है। डेवलपर खुद भी सार्वजनिक सोर्स कोड को बदले बिना सिर्फ़ रिलीज़ की फ़ाइलों में जानबूझकर नुकसानदेह कोड जोड़ सकता है।

SHA-256 हैश का मिलान करके आप जाँच सकते हैं कि आपने वही फ़ाइल डाउनलोड की है जो प्रकाशित की गई थी। [Immutable](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) का निशान यह भी बताता है कि प्रकाशन के बाद फ़ाइल बदली नहीं गई है। मगर सिर्फ़ इन दो बातों से यह पता नहीं चलता कि मूल फ़ाइल वाकई सार्वजनिक सोर्स कोड से बनी थी या नहीं।

इसीलिए UnfocusMute **बिल्ड के स्रोत का प्रमाण** भी उपलब्ध कराता है। इस पर डिजिटल हस्ताक्षर होते हैं। इसमें फ़ाइल का हैश दर्ज होता है और आप देख सकते हैं कि कौन-सा GitHub Actions वर्कफ़्लो चला था और वह किस कमिट से जुड़ा था।

रिलीज़ पेज पर लेखक के तौर पर `github-actions` दिखे और प्रमाण भी सही निकले, तब भी देखें कि GitHub Actions वर्कफ़्लो असल में किस कोड को कंपाइल करता है और कौन-सी फ़ाइलें प्रकाशित करता है। इसकी वजह यह है कि कोई वर्कफ़्लो कहीं और बनी फ़ाइल डाउनलोड करके उसके प्रमाण पर हस्ताक्षर कर सकता है और फ़ाइल को ज्यों का त्यों प्रकाशित कर सकता है।

UnfocusMute का [बिल्ड वर्कफ़्लो](../.github/workflows/ci.yml) Windows पर [बिल्ड और पैकेजिंग स्क्रिप्ट](../scripts/package-windows.ps1) चलाता है। यह स्क्रिप्ट सार्वजनिक सोर्स कोड से प्रोग्राम बनाकर उसे ZIP फ़ाइल में पैक करती है। फिर [रिलीज़ वर्कफ़्लो](../.github/workflows/release.yml) इस ZIP फ़ाइल के लिए प्रमाण तैयार करके उस पर हस्ताक्षर करता है।

<details>
<summary><strong>GitHub CLI से बिल्ड के स्रोत की जाँच करें</strong></summary>

नीचे दी गई PowerShell स्क्रिप्ट GitHub से पता करती है कि रिलीज़ टैग अभी किस कमिट से जुड़ा है। फिर वह ZIP फ़ाइल के लिए जारी SLSA प्रमाण की जाँच करती है।

[GitHub CLI](https://cli.github.com/) इंस्टॉल करें और उस फ़ोल्डर में PowerShell खोलें जहाँ आपने फ़ाइल सहेजी है। अगर साइन इन करने के लिए कहा जाए, तो `gh auth login` चलाएँ।

पूरी स्क्रिप्ट एक साथ चलाएँ। जब PowerShell आपसे रिलीज़ टैग माँगे, तो रिलीज़ पेज पर दिखाया गया टैग दर्ज करें।

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "इस फ़ोल्डर में ऐसी कोई ZIP फ़ाइल नहीं मिली जिसके नाम में UnfocusMute हो।"
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "जिस ZIP फ़ाइल की जाँच करनी है उसका नंबर दर्ज करें"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "सूची में दिया गया कोई नंबर चुनें।"
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "रिलीज़ टैग दर्ज करें (जैसे v2.0.1)").Trim()
        Write-Host
        if (-not $version) { throw "रिलीज़ टैग दर्ज करना ज़रूरी है।" }

        # संस्करण संख्या के आगे v लगाना ज़रूरी नहीं है।
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # सिर्फ़ कमिट का SHA
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "रिलीज़ टैग से जुड़े कमिट का SHA नहीं मिल सका।"
        }

        $verifyArgs = @(
            '-R', $repo                           # सिर्फ़ इसी रिपॉज़िटरी के प्रमाण मान्य हैं
            '--source-ref', $tagRef               # रिलीज़ टैग का मिलान
            '--source-digest', $commitSha         # GitHub से मिले कमिट के SHA से मिलान
            '--signer-workflow', $workflow        # हस्ताक्षर करने वाले वर्कफ़्लो की जाँच
            '--deny-self-hosted-runners'          # सेल्फ़-होस्टेड रनर पर बने प्रमाण स्वीकार नहीं किए जाते
        )

        # gh प्रगति के संदेश भी stderr पर भेजता है, इसलिए स्क्रिप्ट एग्ज़िट कोड जाँचती है।
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "बिल्ड के स्रोत की पुष्टि नहीं हो सकी। $details"
        }

        "बिल्ड के स्रोत की पुष्टि हो गई: $($zip.Name) ($version)"
        "सत्यापित कमिट का SHA: $commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

जाँच सफल होने पर स्क्रिप्ट कमिट का SHA और GitHub पर उस कमिट में हुए बदलावों का लिंक दिखाती है। उस समय का पूरा सोर्स कोड, दोनों वर्कफ़्लो और बिल्ड स्क्रिप्ट देखने के लिए कमिट पेज पर `Browse files` चुनें।

अगर आपको उस सोर्स कोड और बिल्ड प्रक्रिया पर भरोसा है, तो आप इस पैकेज का इस्तेमाल निश्चिंत होकर कर सकते हैं।

</details>

<details>
<summary><strong>GitHub CLI के बिना सिर्फ़ चेकसम मिलाएँ</strong></summary>

बिल्ड के स्रोत की जाँच में ZIP फ़ाइल के हैश का मिलान भी होता है। अगर जाँच सफल रही है, तो अलग से चेकसम मिलाने की ज़रूरत नहीं है।

GitHub CLI के बिना सिर्फ़ फ़ाइल की अखंडता जाँचने के लिए एक ही रिलीज़ से ZIP फ़ाइल और `UnfocusMute-windows-x64.zip.sha256` डाउनलोड करें और दोनों को एक ही फ़ोल्डर में सहेजें। उस फ़ोल्डर में PowerShell खोलें और नीचे दी गई पूरी स्क्रिप्ट एक साथ चलाएँ।

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "इस फ़ोल्डर में ऐसी कोई .$extension फ़ाइल नहीं मिली जिसके नाम में UnfocusMute हो।"
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "जिस .$extension फ़ाइल का इस्तेमाल करना है उसका नंबर दर्ज करें"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "सूची में दिया गया कोई नंबर चुनें।"
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # चेकसम फ़ाइल में हैश और ZIP फ़ाइल के मूल नाम के बीच दो स्पेस होते हैं।
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "SHA-256 सत्यापन विफल हुआ।"
        }

        "SHA-256 सत्यापित: $($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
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
