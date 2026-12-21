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
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-2563a1?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Baixar UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Baixar o ZIP mais recente para Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Versão mais recente"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Licença Apache-2.0"></a>
  </p>

  <br>
  <p>Silencia automaticamente os jogos e apps selecionados quando você muda de janela e reativa o som quando você volta para eles.</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_pt.png" width="700" alt="Janela principal do UnfocusMute">
  </p>
</div>

---

<br>

### O que é o UnfocusMute?

O UnfocusMute é um app leve que fica na bandeja do sistema do Windows. Ele silencia automaticamente os jogos e apps que você escolher quando vão para segundo plano e reativa o som quando voltam ao primeiro plano.

Se o jogo não tem a opção de silenciar o áudio em segundo plano, esse recurso é especialmente útil ao trocar de janela com `Alt`+`Tab`. Ele também funciona com outros apps, como o navegador.

O app é nativo do Windows e foi escrito em Rust. O executável tem cerca de 500 KB e não exige instalação nem um ambiente de execução adicional.

<br>

## Download

Compatível com Windows 10 (versão 1703 ou posterior) e Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Baixar UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-pt.svg" alt="Baixar para Windows (x64)"></a>

Descompacte o arquivo ZIP que você baixou e mova a pasta `UnfocusMute-windows-x64` para onde quiser guardá-la.<br>
Depois, execute o arquivo `.exe` dessa pasta (por exemplo, `UnfocusMute-v2.0.1.exe`).

> **Observação:** Como a assinatura de código tem um custo alto, o executável do Windows é distribuído sem assinatura. Por isso, na primeira execução, pode aparecer um aviso do SmartScreen ou de “editor desconhecido”. Para verificar a origem e a integridade do arquivo, consulte [Transparência e verificação dos arquivos de distribuição](#transparência-e-verificação-dos-arquivos-de-distribuição).

<br>

## Uso

1. Abra o UnfocusMute.
2. Abra o jogo ou app que deseja registrar e reproduza algum som para que ele apareça na lista `Áudio detectado`.
3. Volte ao UnfocusMute, selecione o app na lista ou digite o nome do arquivo e clique em `Registrar`.

Pronto!

> **O app não aparece na lista?** Mude de `Áudio detectado` para `Todos os apps` para ver todos os apps em execução.<br>
> Se não souber o nome do arquivo, [veja como encontrá-lo](#encontrar-o-nome-do-arquivo-do-app).

### Encontrar o nome do arquivo do app

1. Abra o jogo ou app que você quer registrar e depois abra o Gerenciador de Tarefas do Windows.
2. Em `Processos`, ordene a lista pelo uso de `CPU`, do maior para o menor, depois clique com o botão direito no app e selecione `Propriedades`.
3. Na janela de propriedades, confira o nome do arquivo com a extensão, como `game.exe`.

### Dicas

- Quando aparecer uma sugestão de nome de arquivo no campo de pesquisa, pressione `Tab` ou `Enter` para completar o nome.
- Na lista de apps registrados, abra o menu com o botão direito do mouse para pausar ou retomar o monitoramento apenas dos apps selecionados.
- Você pode usar o UnfocusMute sem mouse com `Tab`, as teclas de seta (`←` `↑` `↓` `→`), `Enter` e `Esc`.
- Arraste os apps registrados para reorganizar a lista. Use `Ctrl+↑` ou `Ctrl+↓` para mover o app selecionado uma posição para cima ou para baixo.
- Segure `Ctrl` e clique nos apps para selecioná-los um a um. Para selecionar vários em sequência, clique no primeiro e depois no último enquanto segura `Shift`.
- Na lista de apps registrados, clique duas vezes no app para adicionar uma nota ou clique nele com o botão direito e escolha `Editar nota`.
- Se você silenciar um app manualmente, o UnfocusMute o manterá silenciado. Assim, se o app tiver várias sessões de áudio, você pode ouvir só a que quiser. Pause o monitoramento, silencie as outras sessões no `Mixer de volume` do Windows e retome o monitoramento.

<br>

## Solução de problemas

**O app está sem som:** Se o UnfocusMute fechar inesperadamente, o app pode continuar silenciado. Abra o `Mixer de volume` do Windows e reative o som desse app.

**Se aparecer uma mensagem de erro na parte superior da janela principal**, clique nela para ver a explicação e os dados de diagnóstico.

Se o problema continuar, [abra uma issue no GitHub](https://github.com/ilsd7/UnfocusMute/issues/new/choose).

Se você suspeitar de uma vulnerabilidade de segurança, não publique os detalhes em uma issue pública. Siga as instruções em [SECURITY.md](../SECURITY.md) para relatá-la em privado.

<br>

## Vale saber

**Compatibilidade com sistemas antitrapaça:** O UnfocusMute consulta o Windows para identificar a janela em primeiro plano e usa o Core Audio para controlar o som. Como funciona fora do processo do jogo, deve ser compatível com a maioria dos sistemas antitrapaça, mas não há garantia de compatibilidade com todos os jogos.

<details>
<summary><strong>Registro por PID</strong></summary>

Por padrão, o registro vale para todos os processos com o mesmo nome de arquivo. Para silenciar apenas um deles, marque `PID` e selecione o processo na lista. Se o PID mudar ao reiniciar o app, será preciso registrar o novo PID.

No Windows, a sessão de áudio e a janela em primeiro plano podem ter PIDs diferentes. Por isso, nem sempre é possível saber de qual janela vem o som apenas pelo PID. Se você mudar para a janela de outro processo com o mesmo nome de arquivo, o UnfocusMute entende que você voltou ao app registrado e reativa o som.

Por isso, não é possível manter apenas um processo silenciado enquanto você usa outra janela aberta pelo mesmo executável. Ao trabalhar em outro app, você pode silenciar só o processo que registrou por PID e continuar ouvindo os demais.

</details>

<br>

## Arquivo de configuração

Se precisar verificar ou fazer backup do arquivo de configuração diretamente, clique em `Abrir pasta de configurações` em Configurações. O Explorador de Arquivos abre a pasta `%APPDATA%\UnfocusMute`, onde as configurações são salvas.

Você também pode editar o `config.json` diretamente. Quando o UnfocusMute recupera automaticamente um arquivo de configuração danificado, ele salva uma cópia do original como `config.invalid-<timestamp>.json` e cria um novo arquivo com as configurações em uso ou os valores padrão.

<br>

## Segurança e privacidade

O UnfocusMute é totalmente local. Funciona normalmente mesmo sem conexão com a internet e não exige permissões de administrador. Também não faz solicitações de rede automáticas, não usa telemetria, não envia relatórios de falha, não registra logs remotamente nem coleta dados.

A detecção de sessões de áudio e o controle de silenciamento usam apenas as APIs Core Audio do Windows. O UnfocusMute não injeta código nos apps monitorados, não lê a memória deles nem intercepta os dados de entrada que eles recebem.

<details>
<summary><strong>Informações salvas</strong></summary>

O UnfocusMute salva apenas as configurações necessárias para funcionar em `%APPDATA%\UnfocusMute\config.json`.

- Nomes dos arquivos dos processos registrados e ordem em que aparecem na lista
- PIDs registrados diretamente
- Se o monitoramento está ativado para cada app registrado
- Quais apps registrados foram silenciados pelo UnfocusMute
- Notas que você escrever
- Idioma, tema, opções de inicialização e outras configurações do app
- Posição e tamanho da janela

Se você ativar `Iniciar automaticamente ao fazer login no Windows`, o caminho do executável será salvo no valor `UnfocusMute` da chave `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`. Se você também ativar `Iniciar na bandeja do sistema`, o comando de inicialização incluirá o argumento `--minimized`.

O UnfocusMute salva apenas as informações acima e não as envia para fora do dispositivo.

</details>

<details>
<summary><strong>Remover completamente o UnfocusMute</strong></summary>

1. Se você ativou `Iniciar automaticamente ao fazer login no Windows`, desative essa opção primeiro em `Configurações`.
2. Clique com o botão direito no ícone da bandeja e selecione `Sair`.
3. Exclua as pastas `UnfocusMute-windows-x64` e `%APPDATA%\UnfocusMute`.

Se você já tiver excluído o executável e não puder desativar o início automático, exclua o valor `UnfocusMute` em `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

</details>

<br>

## Transparência e verificação dos arquivos de distribuição

Valorizo a transparência e a privacidade. Por isso, publico estas instruções para que qualquer pessoa possa verificar por conta própria a origem e a integridade dos arquivos que distribuo.

A verificação é opcional, mas entender por que ela é útil também ajuda na hora de baixar outros programas de código aberto.

### Por que verificar os arquivos da versão?

Mesmo que o código-fonte público seja seguro, isso não garante que os arquivos da versão publicada no GitHub também sejam. Um invasor pode assumir o controle da conta de um desenvolvedor e publicar arquivos maliciosos. Um desenvolvedor mal-intencionado também pode inserir código malicioso apenas nos arquivos que distribui, sem alterar o código-fonte público.

Ao comparar os hashes SHA-256, você pode conferir se o arquivo baixado é idêntico ao publicado. A marca [Immutable](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) também indica que o arquivo não foi substituído após a publicação. Mesmo assim, só com essas informações não dá para saber se o arquivo original foi gerado a partir do código-fonte público.

Para que você possa rastrear a origem dos arquivos, o UnfocusMute fornece uma **atestação de proveniência**. Esse registro assinado contém o hash do arquivo e indica qual fluxo de trabalho do GitHub Actions foi executado e qual commit foi usado nessa execução.

Mesmo que `github-actions` apareça como autor da versão e a atestação seja válida, confira no fluxo de trabalho qual código é de fato compilado e quais arquivos são publicados. Isso porque um fluxo de trabalho pode baixar um arquivo compilado em outro ambiente, gerar uma atestação assinada para ele e publicá-lo sem alterações.

No UnfocusMute, o [fluxo de compilação](../.github/workflows/ci.yml) executa o [script de compilação e empacotamento](../scripts/package-windows.ps1) no Windows para gerar o ZIP a partir do código-fonte público. Em seguida, o [fluxo de publicação](../.github/workflows/release.yml) gera e assina a atestação de proveniência desse ZIP.

<details>
<summary><strong>Verificar a origem da compilação com o GitHub CLI</strong></summary>

O script do PowerShell abaixo consulta no GitHub para qual commit a tag da versão aponta no momento. Em seguida, verifica a atestação de proveniência SLSA do ZIP.

[Instale o GitHub CLI](https://cli.github.com/) e abra o PowerShell na pasta onde você salvou o arquivo. Se o GitHub CLI pedir que você faça login, execute `gh auth login`.

Execute o script inteiro. Quando solicitado, digite a tag que aparece na página da versão.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "Nenhum arquivo ZIP nesta pasta tem UnfocusMute no nome."
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Digite o número do arquivo ZIP que deseja verificar"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Escolha um número da lista."
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "Digite a tag da versão (por exemplo, v2.0.1)").Trim()
        Write-Host
        if (-not $version) { throw "É preciso informar a tag da versão." }

        # O prefixo v é opcional.
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # Apenas o SHA do commit
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "Não foi possível obter o SHA do commit associado à tag."
        }

        $verifyArgs = @(
            '-R', $repo                           # Limita a verificação a este repositório
            '--source-ref', $tagRef               # Confere a tag da versão
            '--source-digest', $commitSha         # Compara o SHA com o obtido no GitHub
            '--signer-workflow', $workflow        # Exige a assinatura deste fluxo de trabalho
            '--deny-self-hosted-runners'          # Rejeita atestações de executores auto-hospedados
        )

        # O gh também usa stderr para mostrar o progresso. Por isso, o script confere o código de saída.
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "Não foi possível verificar a procedência da compilação. $details"
        }

        "Origem da compilação verificada: $($zip.Name) ($version)"
        "SHA do commit verificado: $commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

Se a verificação for bem-sucedida, o script exibirá o SHA do commit e um link para as alterações no GitHub. Na página do commit, selecione `Browse files` para conferir o código-fonte completo, os dois fluxos de trabalho e o script de compilação daquela versão.

Se você confia nesse código e no processo de compilação, pode usar o pacote com tranquilidade.

</details>

<details>
<summary><strong>Comparar a soma de verificação sem o GitHub CLI</strong></summary>

A verificação da origem da compilação já inclui a conferência do hash do ZIP. Se ela foi bem-sucedida, você pode pular esta comparação.

Para verificar apenas a integridade do arquivo sem usar o GitHub CLI, baixe o ZIP e `UnfocusMute-windows-x64.zip.sha256` da mesma versão. Salve os dois na mesma pasta, abra o PowerShell nessa pasta e execute o script abaixo por inteiro.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "Nenhum arquivo .$extension nesta pasta tem UnfocusMute no nome."
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Digite o número do arquivo .$extension que deseja usar"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Escolha um número da lista."
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # Dois espaços separam o hash do nome original do ZIP.
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "A verificação SHA-256 falhou."
        }

        "SHA-256 verificado: $($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
```

</details>

<br>

## Compilar a partir do código-fonte

O alvo recomendado para as versões publicadas é `x86_64-pc-windows-msvc`. Execute os comandos abaixo no PowerShell 7 a partir da raiz do repositório.

Ferramentas necessárias:

- Rust (versão definida em [`rust-toolchain.toml`](../rust-toolchain.toml))
- Ferramentas de Compilação do Microsoft C++ (MSVC para x64/x86)
- SDK do Windows 10 (versão 1703 ou posterior) ou do Windows 11

<details>
<summary>Mostrar comandos de compilação e empacotamento</summary>

Se você usa rustup e ainda não instalou o alvo x64 MSVC, execute `rustup target add x86_64-pc-windows-msvc`.

**Compilar apenas o executável**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

Executável:

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**Criar o ZIP para distribuição**

O script abaixo compila o executável e cria o ZIP em uma única etapa. Para reduzir o tamanho do executável x64, execute primeiro `rustup component add rust-src`. Assim, o script também otimiza a biblioteca padrão do Rust com opções experimentais de compilação.

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

O script gera `dist\UnfocusMute-windows-x64.zip` e o arquivo de verificação SHA-256 `dist\UnfocusMute-windows-x64.zip.sha256`. O ZIP contém `UnfocusMute-v<version>.exe`, `LICENSE` e `THIRD_PARTY_NOTICES.md`.

**Atualizar os avisos de licenças de terceiros**

Você só precisa do `cargo-about` para atualizar `THIRD_PARTY_NOTICES.md`.

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## Licença

Apache License 2.0. Veja [LICENSE](../LICENSE) para mais detalhes.

Veja [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) para os avisos de licenças de crates Rust de terceiros.
