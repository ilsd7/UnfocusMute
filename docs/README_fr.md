<img align="left" src="../assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    Coupe automatiquement le son des jeux et applications de votre choix lorsqu’ils passent en arrière-plan<br>
    et le rétablit quand vous y revenez.
  </li>
</ul>

<br clear="left">

<div align="center">
  <p>
    <a href="../README.md"><img src="https://img.shields.io/badge/English-485665?style=flat" alt="English"></a>
    <a href="README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-485665?style=flat" alt="한국어"></a>
    <a href="README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-485665?style=flat" alt="日本語"></a>
    <a href="README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-485665?style=flat" alt="简体中文"></a>
    <a href="README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-485665?style=flat" alt="Español"></a>
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-2563a1?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Télécharger UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Télécharger la dernière archive ZIP pour Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Dernière version"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Licence Apache-2.0"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_fr.png" width="800" alt="Fenêtre principale d’UnfocusMute">
  </p>
</div>

---

<br>

## À quoi sert UnfocusMute ?

UnfocusMute est une application légère qui s’exécute dans la zone de notification de Windows. Elle coupe automatiquement le son des jeux et applications de votre choix lorsqu’ils passent en arrière-plan et le rétablit à leur retour au premier plan.

C’est particulièrement pratique si un jeu ne propose pas de couper le son en arrière-plan et que vous le laissez tourner pendant que vous passez à autre chose avec `Alt`+`Tab`. Vous pouvez aussi l’utiliser avec n’importe quelle autre application, y compris votre navigateur.

UnfocusMute est une application Windows native écrite en Rust. Son exécutable pèse environ 500 ko et se lance sans installation. Aucun environnement d’exécution supplémentaire n’est nécessaire.

<br>

## Téléchargement

Compatible avec Windows 10 (version 1703 ou ultérieure) et Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Télécharger UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-fr.svg" alt="Télécharger pour Windows (x64)"></a>

Extrayez l’archive ZIP et déplacez le dossier `UnfocusMute-windows-x64` à l’emplacement de votre choix.<br>
Lancez ensuite le fichier `.exe` qui s’y trouve (par exemple `UnfocusMute-v2.0.0.exe`).

> **Remarque :** La signature de code étant coûteuse, l’exécutable Windows est distribué sans signature. Un avertissement SmartScreen ou « éditeur inconnu » peut donc s’afficher au premier lancement. Pour vérifier l’origine et l’intégrité du fichier, consultez [Transparence et vérification des fichiers publiés](#transparence-et-vérification-des-fichiers-publiés).

<br>

## Utilisation

1. Lancez UnfocusMute.
2. Ouvrez le jeu ou l’application à ajouter. Son nom apparaîtra dans la liste `Audio détecté` dès les premiers sons.
3. Revenez dans UnfocusMute, sélectionnez l’application dans la liste ou saisissez son nom de fichier, puis cliquez sur `Ajouter`.

Et voilà !

> **L’application n’apparaît pas dans la liste ?** Passez du filtre `Audio détecté` à `Toutes les applis` pour voir toutes les applications en cours d’exécution.<br>
> Si vous ne connaissez pas le nom du fichier, [voici comment le trouver](#trouver-le-nom-de-fichier-de-lapplication).

### Trouver le nom de fichier de l’application

1. Lancez le jeu ou l’application à ajouter, puis ouvrez le Gestionnaire des tâches de Windows.
2. Dans `Processus`, triez les applications par utilisation décroissante du `Processeur`, puis faites un clic droit sur l’application voulue et choisissez `Propriétés`.
3. Dans la fenêtre des propriétés, relevez le nom du fichier avec son extension, par exemple `game.exe`.

### Astuces

- Si la fin du nom de fichier apparaît en grisé dans le champ de recherche, appuyez sur `Tab` ou `Entrée` pour compléter le nom automatiquement.
- Dans la liste des applications ajoutées, un clic droit permet de suspendre ou de reprendre la surveillance uniquement pour les applications sélectionnées.
- Vous pouvez utiliser UnfocusMute sans souris avec `Tab`, les touches fléchées (`←` `↑` `↓` `→`) et `Entrée`.
- Faites glisser les applications pour les réorganiser dans la liste. Au clavier, `Ctrl+↑` et `Ctrl+↓` permettent de déplacer l’application sélectionnée d’un rang vers le haut ou vers le bas.
- Cliquez sur les applications en maintenant la touche `Ctrl` enfoncée pour les sélectionner une à une. Pour sélectionner plusieurs applications consécutives, cliquez sur la première, puis sur la dernière en maintenant la touche `Maj` enfoncée.
- Dans la liste des applications ajoutées, double-cliquez sur celle de votre choix pour ajouter une note. Vous pouvez aussi faire un clic droit dessus et choisir `Modifier la note`.
- Si vous coupez vous-même le son d’une application, UnfocusMute conserve ce réglage. Lorsqu’une application utilise plusieurs sessions audio, vous pouvez ainsi n’en écouter qu’une. Suspendez la surveillance, coupez le son des autres sessions dans le `Mélangeur de volume` de Windows, puis reprenez la surveillance.

<br>

## Dépannage

**Aucun son dans l’application :** Si UnfocusMute se ferme de manière inattendue, l’application peut rester en sourdine. Ouvrez le `Mélangeur de volume` de Windows et rétablissez le son de cette application.

**Si un message d’erreur s’affiche en haut de la fenêtre principale**, cliquez dessus pour consulter l’explication et les informations de diagnostic.

Si le problème persiste, [ouvrez une issue sur GitHub](https://github.com/ilsd7/UnfocusMute/issues/new/choose).

Si vous soupçonnez une faille de sécurité, ne publiez pas les détails dans une issue publique. Suivez les instructions de [SECURITY.md](../SECURITY.md) pour la signaler en privé.

<br>

## Bon à savoir

**Compatibilité anti-triche :** UnfocusMute interroge Windows pour identifier la fenêtre au premier plan et contrôle le son via Core Audio. Comme il fonctionne en dehors du jeu, nous nous attendons à ce qu’il soit compatible avec la plupart des systèmes anti-triche, sans pouvoir le garantir pour tous les jeux.

**Ajout par PID :** Par défaut, l’ajout d’une application concerne tous les processus portant le même nom de fichier. Pour couper le son d’un seul d’entre eux, cochez `PID` et sélectionnez-le dans la liste. Si le PID change au redémarrage de l’application, vous devrez ajouter le nouveau PID.

Sous Windows, la session audio et la fenêtre au premier plan peuvent avoir des PID différents. Le PID seul ne permet donc pas toujours d’identifier la fenêtre à laquelle le son est associé. Si vous passez à la fenêtre d’un autre processus portant le même nom de fichier, UnfocusMute considère que vous êtes de retour dans l’application que vous avez ajoutée et rétablit le son. Vous ne pouvez pas garder une instance en sourdine pendant que vous utilisez une autre fenêtre du même exécutable. Lorsque vous travaillez dans une autre application, vous pouvez ne couper le son que du processus ajouté par PID et continuer à entendre les autres.

<br>

## Fichier de configuration

Pour consulter ou sauvegarder directement le fichier de configuration, cliquez sur `Ouvrir le dossier des paramètres` dans Paramètres. L’Explorateur de fichiers ouvre le dossier `%APPDATA%\UnfocusMute`, où les paramètres sont enregistrés.

Vous pouvez également modifier directement `config.json`. Lorsqu’UnfocusMute récupère automatiquement un fichier de configuration endommagé, il en sauvegarde une copie sous le nom `config.invalid-<timestamp>.json`, puis crée un nouveau fichier à partir des réglages en cours ou des valeurs par défaut.

<br>

## Sécurité et confidentialité

UnfocusMute s’exécute entièrement en local. L’application fonctionne normalement même sans connexion Internet et ne demande pas de droits administrateur. Elle n’effectue pas non plus de requêtes réseau automatiques, n’utilise pas de télémétrie, n’envoie pas de rapports de plantage, n’effectue aucune journalisation distante et ne collecte pas de données.

La détection des sessions audio et le contrôle du son utilisent uniquement les API Core Audio de Windows. UnfocusMute n’injecte pas de code dans les applications ciblées, ne lit pas leur mémoire et n’intercepte pas les entrées qui leur sont destinées.

<details>
<summary><strong>Informations stockées</strong></summary>

UnfocusMute stocke uniquement les réglages nécessaires à son fonctionnement dans `%APPDATA%\UnfocusMute\config.json`.

- Noms des processus ajoutés et ordre d’affichage dans la liste
- PID ajoutés directement
- Les applications qu’UnfocusMute a mises en sourdine parmi celles que vous avez ajoutées
- Notes saisies
- Langue et paramètres choisis
- Position et taille de la fenêtre

Si vous activez le démarrage automatique à l’ouverture de session Windows, le chemin de l’exécutable actuel est aussi enregistré dans la valeur `UnfocusMute` sous `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

UnfocusMute enregistre uniquement les informations ci-dessus. Elles restent sur votre appareil.

</details>

<details>
<summary><strong>Supprimer complètement UnfocusMute</strong></summary>

1. Si vous avez activé `Lancer à l’ouverture de session Windows`, désactivez d’abord cette option dans `Paramètres`.
2. Faites un clic droit sur l’icône de la zone de notification, puis sélectionnez `Quitter`.
3. Supprimez les dossiers `UnfocusMute-windows-x64` et `%APPDATA%\UnfocusMute`.

Si vous avez déjà supprimé l’exécutable et ne pouvez plus désactiver le démarrage automatique, supprimez la valeur `UnfocusMute` sous `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

</details>

<br>

## Transparence et vérification des fichiers publiés

UnfocusMute est conçu pour être utilisé en toute sécurité dans les environnements courants. La plupart des utilisateurs n’ont donc pas besoin de suivre les étapes de vérification ci-dessous.

Cependant, si vous préférez ne pas vous fier uniquement au développeur ou si vous accordez une importance particulière à la sécurité de la chaîne d’approvisionnement logicielle, vous pouvez suivre cette procédure publique pour vérifier l’origine et l’intégrité des fichiers téléchargés.

### Pourquoi une vérification distincte est nécessaire

Même après avoir examiné le code source du dépôt et l’avoir jugé sûr, vous ne pouvez pas conclure que les fichiers d’une version publiée sur GitHub ont effectivement été produits à partir de ce code. Si le compte du développeur est compromis ou si les droits de publication sont détournés, des fichiers sans rapport avec le code source publié pourraient être distribués.

La comparaison des hachages SHA-256 permet de confirmer qu’un fichier téléchargé correspond à la somme de contrôle publiée, mais elle ne prouve pas à partir de quel code source ni dans quel environnement de compilation il a été produit.

Afin de traiter ces risques de chaîne d’approvisionnement de façon transparente, UnfocusMute publie une méthode permettant de vérifier directement qu’un fichier joint à une version publiée sur GitHub est un artefact officiel généré par GitHub Actions à partir du commit référencé par le tag de cette version.

<details>
<summary><strong>Afficher la procédure de vérification</strong></summary>

### Vérifier l’origine de la compilation

Utilisez `UnfocusMute-windows-x64.zip` tel que vous l’avez téléchargé depuis la page de la version. [Installez GitHub CLI](https://cli.github.com/), puis ouvrez PowerShell dans le dossier où vous avez enregistré le fichier. Si GitHub CLI vous demande de vous connecter, exécutez `gh auth login`.

Remplacez `vX.Y.Z` par le tag indiqué sur la page de la version, puis exécutez les commandes ci-dessous. GitHub CLI récupère sur GitHub le relevé de compilation signé de l’archive (attestation de provenance SLSA).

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

GitHub CLI compare l’empreinte SHA-256 de l’archive à la valeur enregistrée et vérifie que le workflow de publication du tag choisi a signé l’attestation sur un exécuteur hébergé par GitHub. Une vérification réussie confirme que vous avez téléchargé le paquet officiel produit par GitHub Actions à partir du code source public de cette version. Si vous faites confiance à ce code et au processus de compilation, vous pouvez utiliser le paquet en toute tranquillité.

### Comparer la somme de contrôle (facultatif)

Téléchargez aussi `UnfocusMute-windows-x64.zip.sha256` depuis la même page et placez-le dans le même dossier que l’archive. Les commandes suivantes comparent l’empreinte SHA-256 de l’archive à la valeur indiquée dans le fichier de contrôle.

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "La vérification SHA-256 a échoué."
}

"SHA-256 vérifié : $actualHash"
```

</details>

<br>

## Compiler depuis le code source

La cible recommandée pour les versions publiées est `x86_64-pc-windows-msvc`. Exécutez les commandes ci-dessous dans PowerShell 7 depuis la racine du dépôt.

Outils nécessaires :

- Rust (version indiquée dans [`rust-toolchain.toml`](../rust-toolchain.toml))
- Outils de compilation Microsoft C++ (MSVC pour x64/x86)
- SDK Windows 10 (version 1703 ou ultérieure) ou SDK Windows 11

<details>
<summary>Afficher les commandes de compilation et de création du paquet</summary>

Si vous utilisez rustup et que la cible x64 MSVC manque, ajoutez-la avec `rustup target add x86_64-pc-windows-msvc`.

**Compiler uniquement l’exécutable**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

Exécutable :

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**Créer l’archive ZIP à distribuer**

Ce script compile l’exécutable et crée l’archive ZIP en une seule étape. Pour réduire la taille de l’exécutable x64, lancez d’abord `rustup component add rust-src`. Le script utilisera alors des options de compilation expérimentales pour optimiser aussi la bibliothèque standard de Rust.

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

Le script crée `dist\UnfocusMute-windows-x64.zip` et le fichier de contrôle SHA-256 `dist\UnfocusMute-windows-x64.zip.sha256`. L’archive contient `UnfocusMute-v<version>.exe`, `LICENSE` et `THIRD_PARTY_NOTICES.md`.

**Mettre à jour les mentions de licence des dépendances tierces**

Vous n’avez besoin de `cargo-about` que pour mettre à jour `THIRD_PARTY_NOTICES.md`.

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## Licence

Apache License 2.0. Consultez [LICENSE](../LICENSE) pour les détails.

Consultez [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) pour les mentions de licence des crates Rust tierces.
