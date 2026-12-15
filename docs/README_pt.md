<img align="left" src="../assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    Silencia automaticamente os jogos e apps selecionados quando você muda de janela<br>
    e reativa o som quando você volta para eles.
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
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-2563a1?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Baixar UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Baixar o ZIP mais recente para Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Versão mais recente"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Licença Apache-2.0"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_pt.png" width="800" alt="Janela principal do UnfocusMute">
  </p>
</div>

---

<br>

## O que é o UnfocusMute?

O UnfocusMute é um app leve que fica na bandeja do sistema do Windows. Ele silencia automaticamente os jogos e apps que você escolher quando vão para segundo plano e reativa o som quando voltam ao primeiro plano.

O recurso é especialmente útil quando um jogo não tem opção de silenciar o som em segundo plano e você quer deixá-lo aberto enquanto usa `Alt`+`Tab` para fazer outra coisa. Você também pode usá-lo com qualquer outro app, inclusive o navegador.

O UnfocusMute é um app nativo do Windows escrito em Rust. O executável tem cerca de 500 KB. Você pode abri-lo diretamente, sem instalar o app ou um ambiente de execução adicional.

<br>

## Download

Compatível com Windows 10 (versão 1703 ou posterior) e Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Baixar UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-pt.svg" alt="Baixar para Windows (x64)"></a>

Descompacte o arquivo ZIP que você baixou e mova a pasta `UnfocusMute-windows-x64` para onde quiser guardá-la.<br>
Depois, execute o arquivo `.exe` dessa pasta (por exemplo, `UnfocusMute-v2.0.0.exe`).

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

- Se o restante do nome do arquivo aparecer em cinza no campo de pesquisa, pressione `Tab` ou `Enter` para completar o nome automaticamente.
- Na lista de apps registrados, clique com o botão direito para pausar ou retomar o monitoramento apenas dos apps selecionados.
- Você pode usar o UnfocusMute sem mouse com `Tab`, as teclas de seta (`←` `↑` `↓` `→`) e `Enter`.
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

**Compatibilidade com sistemas antitrapaça:** O UnfocusMute consulta o Windows para identificar a janela em primeiro plano e usa o Core Audio para controlar o som. Como funciona fora do jogo, esperamos que seja compatível com a maioria dos sistemas antitrapaça, mas não podemos garantir isso para todos os jogos.

**Registro por PID:** Por padrão, o registro vale para todos os processos com o mesmo nome de arquivo. Para silenciar apenas um deles, marque `PID` e selecione o processo na lista. Se o PID mudar ao reiniciar o app, será preciso registrar o novo PID.

No Windows, a sessão de áudio e a janela em primeiro plano podem ter PIDs diferentes. Por isso, nem sempre é possível identificar a janela que está reproduzindo o som apenas pelo PID. Se você mudar para a janela de outro processo com o mesmo nome de arquivo, o UnfocusMute entende que você voltou ao app registrado e reativa o som. Não é possível manter uma instância silenciada enquanto você usa outra janela desse executável. Ao trabalhar em outro app, você pode silenciar só o PID registrado e continuar ouvindo as outras instâncias.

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

- Nomes dos processos registrados e ordem em que aparecem na lista
- PIDs registrados diretamente
- Quais apps registrados foram silenciados pelo UnfocusMute
- Notas que você escrever
- Idioma e configurações escolhidos
- Posição e tamanho da janela

Se você ativar o início automático ao fazer login no Windows, o caminho do executável atual também será salvo no valor `UnfocusMute` em `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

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

O UnfocusMute foi projetado para ser usado com segurança em ambientes comuns, portanto a maioria dos usuários não precisa seguir as etapas de verificação abaixo.

Mas, se você preferir não depender apenas da confiança no desenvolvedor ou der especial importância à segurança da cadeia de suprimentos de software, poderá usar este procedimento público para verificar a origem e a integridade dos arquivos baixados.

### Por que uma verificação separada é necessária

Mesmo que você revise o código-fonte do repositório e conclua que ele é seguro, não é possível presumir que os arquivos de uma versão publicada no GitHub foram realmente criados a partir desse código. Se a conta do desenvolvedor for comprometida ou as permissões de publicação forem usadas indevidamente, arquivos sem relação com o código-fonte publicado poderão ser distribuídos.

A comparação de hashes SHA-256 confirma se um arquivo baixado corresponde à soma de verificação publicada, mas não comprova qual código-fonte e qual ambiente de compilação o produziram.

Para tratar esses riscos da cadeia de suprimentos com transparência, o UnfocusMute publica um método que permite verificar diretamente se um arquivo de uma versão publicada no GitHub é um artefato oficial gerado pelo GitHub Actions a partir do commit indicado pela tag dessa versão.

<details>
<summary><strong>Mostrar as etapas de verificação</strong></summary>

### Verificar a origem da compilação

Use o arquivo `UnfocusMute-windows-x64.zip` tal como foi baixado da página da versão. [Instale o GitHub CLI](https://cli.github.com/) e abra o PowerShell na pasta onde você salvou o arquivo. Se o GitHub CLI pedir que você faça login, execute `gh auth login`.

Substitua `vX.Y.Z` pela tag indicada na página da versão e execute os comandos abaixo. O GitHub CLI busca no GitHub o registro de compilação assinado do pacote (atestação de proveniência SLSA).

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

O GitHub CLI compara o hash SHA-256 do arquivo com o valor registrado e verifica se o fluxo de publicação da tag selecionada assinou a atestação em um executor hospedado pelo GitHub. Se a verificação for bem-sucedida, você tem o pacote oficial que o GitHub Actions gerou a partir do código-fonte público dessa versão. Se você confia nesse código e no processo de compilação, pode usar o pacote com tranquilidade.

### Comparar a soma de verificação (opcional)

Na mesma página da versão, baixe também `UnfocusMute-windows-x64.zip.sha256` e salve-o na pasta do arquivo ZIP. Os comandos abaixo comparam o hash SHA-256 do arquivo compactado com o valor indicado no arquivo de verificação.

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "A verificação SHA-256 falhou."
}

"SHA-256 verificado: $actualHash"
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
