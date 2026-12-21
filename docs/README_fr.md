<div align="center">
  <img src="images/app-icon.png" width="128" height="128" alt="">
  <h1>UnfocusMute</h1>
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
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Télécharger UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Télécharger la dernière archive ZIP pour Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Dernière version"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Licence Apache-2.0"></a>
  </p>

  <br>
  <p>Coupe automatiquement le son des jeux et applications de votre choix quand vous passez à une autre fenêtre et le rétablit à votre retour.</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_fr.png" width="700" alt="Fenêtre principale d’UnfocusMute">
  </p>
</div>

---

<br>

### À quoi sert UnfocusMute ?

UnfocusMute est une application légère qui s’exécute dans la zone de notification de Windows. Elle coupe automatiquement le son des jeux et applications de votre choix lorsqu’ils passent en arrière-plan et le rétablit à leur retour au premier plan.

C’est particulièrement pratique quand vous changez de fenêtre avec `Alt`+`Tab` et que le jeu ne propose pas de couper le son en arrière-plan. Cela fonctionne aussi avec d’autres applications, comme votre navigateur.

UnfocusMute est une application Windows native écrite en Rust. Son exécutable pèse environ 500 ko et se lance sans installation. Aucun environnement d’exécution supplémentaire n’est nécessaire.

<br>

## Téléchargement

Compatible avec Windows 10 (version 1703 ou ultérieure) et Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Télécharger UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-fr.svg" alt="Télécharger pour Windows (x64)"></a>

Extrayez l’archive ZIP et déplacez le dossier `UnfocusMute-windows-x64` à l’emplacement de votre choix.<br>
Lancez ensuite le fichier `.exe` qui s’y trouve (par exemple `UnfocusMute-v2.0.1.exe`).

> **Remarque :** La signature de code étant coûteuse, l’exécutable Windows est distribué sans signature. Un avertissement SmartScreen ou « éditeur inconnu » peut donc s’afficher au premier lancement. Pour vérifier l’origine et l’intégrité du fichier, consultez [Transparence et vérification des fichiers publiés](#transparence-et-vérification-des-fichiers-publiés).

<br>

## Utilisation

1. Lancez UnfocusMute.
2. Ouvrez le jeu ou l’application à ajouter, puis lancez la lecture d’un son. Le nom du fichier exécutable s’affiche alors dans la liste `Audio détecté`.
3. Revenez dans UnfocusMute, sélectionnez l’application dans la liste ou saisissez son nom de fichier, puis cliquez sur `Ajouter`.

Et voilà !

> **L’application n’apparaît pas dans la liste ?** Passez du filtre `Audio détecté` à `Toutes les applis` pour voir toutes les applications en cours d’exécution.<br>
> Si vous ne connaissez pas le nom du fichier, [voici comment le trouver](#trouver-le-nom-de-fichier-de-lapplication).

### Trouver le nom de fichier de l’application

1. Lancez le jeu ou l’application à ajouter, puis ouvrez le Gestionnaire des tâches de Windows.
2. Dans `Processus`, triez les applications par utilisation décroissante du `Processeur`, puis faites un clic droit sur l’application voulue et choisissez `Propriétés`.
3. Dans la fenêtre des propriétés, relevez le nom du fichier avec son extension, par exemple `game.exe`.

### Astuces

- Si le champ de recherche vous propose un nom de fichier, appuyez sur `Tab` ou `Entrée` pour le compléter automatiquement.
- Dans la liste des applications ajoutées, utilisez le menu contextuel (clic droit) pour suspendre ou reprendre la surveillance des seules applications sélectionnées.
- Vous pouvez utiliser UnfocusMute sans souris avec `Tab`, les touches fléchées (`←` `↑` `↓` `→`), `Entrée` et `Échap`.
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

**Compatibilité anti-triche :** UnfocusMute interroge Windows pour identifier la fenêtre au premier plan et contrôle le son via Core Audio. Comme il fonctionne en dehors du processus du jeu, il devrait être compatible avec la plupart des systèmes anti-triche. La compatibilité avec tous les jeux ne peut toutefois pas être garantie.

<details>
<summary><strong>Ajout par PID</strong></summary>

Par défaut, l’ajout d’une application concerne tous les processus portant le même nom de fichier. Pour couper le son d’un seul d’entre eux, cochez `PID` et sélectionnez-le dans la liste. Si le PID change au redémarrage de l’application, vous devrez ajouter le nouveau PID.

Sous Windows, la session audio et la fenêtre au premier plan peuvent avoir des PID différents. Le PID seul ne permet donc pas toujours de savoir de quelle fenêtre provient le son. Si vous passez à la fenêtre d’un autre processus portant le même nom de fichier, UnfocusMute considère que vous êtes de retour dans l’application que vous avez ajoutée et rétablit le son.

Vous ne pouvez donc pas laisser un seul processus en sourdine pendant que vous utilisez une autre fenêtre ouverte à partir du même exécutable. En revanche, si vous passez à une autre application, vous pouvez couper le son uniquement pour le processus que vous avez ajouté par PID et continuer à entendre les autres.

</details>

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

- Noms de fichier des processus ajoutés et ordre d’affichage dans la liste
- PID ajoutés directement
- État de la surveillance pour chaque application ajoutée
- Applications ajoutées dont UnfocusMute a coupé le son
- Notes saisies
- Langue, thème, options de démarrage et autres paramètres de l’application
- Position et taille de la fenêtre

Si vous activez `Lancer à l’ouverture de session Windows`, le chemin de l’exécutable est enregistré dans la valeur `UnfocusMute` de la clé `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`. Si vous activez aussi `Démarrer dans la zone de notification`, la commande de démarrage inclut l’argument `--minimized`.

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

Je tiens à la transparence et au respect de la vie privée. C’est pourquoi je publie la marche à suivre pour que chacun puisse vérifier l’origine et l’intégrité des fichiers que je distribue.

Cette vérification est facultative, mais comprendre son intérêt vous sera aussi utile lorsque vous téléchargerez d’autres logiciels open source.

### Pourquoi vérifier les fichiers publiés ?

La sécurité du code source public ne garantit pas celle des fichiers joints à une version publiée sur GitHub. Un attaquant pourrait prendre le contrôle du compte d’un développeur et publier un logiciel malveillant. Un développeur malintentionné pourrait aussi intégrer du code malveillant aux fichiers distribués sans le faire apparaître dans le code source public.

La comparaison des empreintes SHA-256 permet de vérifier que le fichier téléchargé est identique au fichier publié. La mention [Immutable](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) vous assure aussi que personne ne l’a remplacé depuis sa publication. Ces deux éléments ne suffisent toutefois pas à établir que le fichier d’origine a bien été produit à partir du code source public.

Pour vous permettre de retracer l’origine des fichiers, UnfocusMute fournit une **attestation de provenance**. Vous pouvez comparer l’empreinte du fichier téléchargé à celle qui figure dans l’attestation signée. Celle-ci indique aussi quel workflow GitHub Actions a été exécuté et à quel commit correspond cette exécution.

Même si `github-actions` apparaît comme auteur de la version et que l’attestation est valide, vérifiez dans le workflow quel code est réellement compilé et quels fichiers sont publiés. Un workflow peut en effet télécharger un fichier compilé ailleurs, signer une attestation pour ce fichier et le publier tel quel.

Dans le cas d’UnfocusMute, le [workflow de compilation](../.github/workflows/ci.yml) exécute sous Windows le [script de compilation et de création de l’archive](../scripts/package-windows.ps1) pour produire le fichier ZIP à partir du code source public. Le [workflow de publication](../.github/workflows/release.yml) génère et signe ensuite l’attestation de provenance de cette archive.

<details>
<summary><strong>Vérifier la provenance de la compilation avec GitHub CLI</strong></summary>

Le script PowerShell ci-dessous demande à GitHub vers quel commit pointe actuellement le tag de la version, puis vérifie l’attestation de provenance SLSA de l’archive ZIP.

[Installez GitHub CLI](https://cli.github.com/), puis ouvrez PowerShell dans le dossier où vous avez enregistré le fichier. Si GitHub CLI vous demande de vous connecter, exécutez `gh auth login`.

Exécutez le script en entier. Lorsque PowerShell vous le demande, saisissez le tag indiqué sur la page de la version.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "Aucun fichier ZIP de ce dossier ne contient UnfocusMute dans son nom."
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Saisissez le numéro de l’archive ZIP à vérifier"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Choisissez un numéro dans la liste."
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "Saisissez le tag de la version (par exemple, v2.0.1)").Trim()
        Write-Host
        if (-not $version) { throw "Le tag de la version est obligatoire." }

        # Le v initial est facultatif.
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # SHA du commit uniquement
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "Impossible de récupérer le SHA du commit associé au tag."
        }

        $verifyArgs = @(
            '-R', $repo                           # Limite la vérification à ce dépôt
            '--source-ref', $tagRef               # Vérifie le tag de la version
            '--source-digest', $commitSha         # Compare le SHA à celui obtenu sur GitHub
            '--signer-workflow', $workflow        # Exige la signature de ce workflow
            '--deny-self-hosted-runners'          # Exclut les attestations des exécuteurs auto-hébergés
        )

        # gh utilise aussi stderr pour afficher la progression. On vérifie donc le code de sortie.
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "Impossible de vérifier la provenance de l’archive ZIP. $details"
        }

        "Provenance de l’archive vérifiée : $($zip.Name) ($version)"
        "SHA du commit vérifié : $commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

Si la vérification réussit, le script affiche le SHA du commit et un lien vers les modifications sur GitHub. Sur la page du commit, sélectionnez `Browse files` pour consulter l’intégralité du code source, les deux workflows et le script de compilation tels qu’ils étaient à ce moment-là.

Si vous faites confiance à ce code et au processus de compilation, vous pouvez utiliser le programme en toute tranquillité.

</details>

<details>
<summary><strong>Comparer les sommes de contrôle sans GitHub CLI</strong></summary>

La vérification de la provenance inclut déjà le contrôle de l’empreinte de l’archive ZIP. Si elle a réussi, vous pouvez ignorer cette comparaison.

Pour vérifier uniquement l’intégrité du fichier sans utiliser GitHub CLI, téléchargez l’archive ZIP et `UnfocusMute-windows-x64.zip.sha256` depuis la page de la même version. Enregistrez les deux fichiers dans un même dossier, ouvrez PowerShell dans ce dossier et exécutez le script ci-dessous en entier.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "Aucun fichier .$extension de ce dossier ne contient UnfocusMute dans son nom."
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Saisissez le numéro du fichier .$extension à utiliser"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Choisissez un numéro dans la liste."
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # Deux espaces séparent l’empreinte du nom d’origine de l’archive ZIP.
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "La vérification SHA-256 a échoué."
        }

        "SHA-256 vérifié : $($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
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
