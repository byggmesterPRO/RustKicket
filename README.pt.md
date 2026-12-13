<div align="center">

# RustKicket

**Um cliente desktop para Kick no Windows: leve, rápido e que respeita a sua privacidade.**

[English](README.md) · [Türkçe](README.tr.md) · [Español](README.es.md) · **Português** · [Русский](README.ru.md) · [العربية](README.ar.md)

![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Linguagem](https://img.shields.io/badge/linguagem-Rust-B7410E?logo=rust)
![Licença](https://img.shields.io/badge/licen%C3%A7a-MIT-green)
![Telemetria](https://img.shields.io/badge/telemetria-nenhuma-brightgreen)

[Recursos](#recursos) · [Instalação](#instalação) · [Opções de conta](#opções-de-conta-opcional) ·
[Privacidade e segurança](#privacidade-e-segurança) · [Compilar](#compilar-a-partir-do-código-fonte)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/vitrin-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/vitrin-acik.png">
  <img alt="RustKicket: um cliente desktop para Kick leve, rápido e que respeita a sua privacidade. Sem conta, sem telemetria, 100% Rust, código aberto." src="docs/gorseller/vitrin-koyu.png" width="100%">
</picture>

> [!NOTE]
> O RustKicket é um projeto independente. Não é um produto oficial do Kick e não tem vínculo com o Kick.

## Por que o RustKicket?

- **Não precisa de conta.** Abra uma live e assista. Criar conta, entrar ou configurar qualquer coisa nunca é obrigatório.
- **Leve.** Escrito inteiramente em Rust; nenhum motor de navegador roda dentro do app principal.
- **Sem anúncios e sem telemetria.** O app só se comunica com os servidores do Kick (e com o GitHub para a verificação opcional de atualizações), e cada execução dos testes verifica isso automaticamente.
- **Sua senha nunca entra no app.** Se você decidir entrar, faz isso na própria página do Kick, numa janela separada.

## Recursos

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/ozellikler-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/ozellikler-acik.png">
  <img alt="Recursos: navegar, assistir, ler o chat, favoritos locais, temas e seis idiomas funcionam sem conta; enviar mensagens e a lista de canais seguidos do Kick exigem um login opcional." src="docs/gorseller/ozellikler-koyu.png" width="100%">
</picture>

| Área | O que você tem | Precisa de conta? |
|---|---|---|
| **Navegar** | Lives e categorias, busca de canais, filtro de idioma, ordenação, prévia ao vivo nos cards | Não |
| **Assistir** | Escolha de qualidade, modo cinema, tela cheia, modo Estável / Baixa latência, modo só áudio | Não |
| **Ler o chat** | Insígnias, emotes, regras do chat; ao fechar o chat, a conexão é totalmente encerrada | Não |
| **Favoritos locais** | Salve canais com o botão de estrela; a lista fica só neste computador | Não |
| **Escrever no chat** | Converse com a sua conta Kick | Sim ([opcional](#opções-de-conta-opcional)) |
| **Lista de seguidos do Kick** | Os canais que você segue no Kick e se estão ao vivo; seguir / deixar de seguir com o próprio botão do Kick | Sim ([opcional](#opções-de-conta-opcional)) |
| **Aparência** | Três temas (Preto AMOLED, Escuro, Claro), tamanho da interface de 70% a 130% | Não |
| **Idiomas** | English, Türkçe, Español, Português, Русский, العربية | Não |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/temalar-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/temalar-acik.png">
  <img alt="Temas e idiomas: temas Preto AMOLED, Escuro e Claro, tamanho da interface de 70% a 130%, seis idiomas." src="docs/gorseller/temalar-koyu.png" width="100%">
</picture>

## Instalação

**Requisitos:** Windows 10 ou 11 (64 bits). Para entrar com uma conta Kick também é preciso o Microsoft Edge
WebView2, que já vem instalado no Windows 11.

1. Baixe `RustKicket-<versão>-windows-x64.zip` na página de [Releases](../../releases).
2. Extraia o zip em qualquer pasta.
3. Execute `rustkicket.exe`.

Não há instalador. Os componentes do GStreamer necessários para o vídeo já vêm no pacote. Para desinstalar, basta
apagar a pasta. Se quiser remover também os seus dados pessoais, veja
[Onde os dados ficam guardados?](#onde-os-dados-ficam-guardados)

## Opções de conta (opcional)

O RustKicket tem três níveis de uso. O padrão não precisa de conta; os outros dois são totalmente opcionais e podem
ser ativados ou desativados a qualquer momento.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/hesap-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/hesap-acik.png">
  <img alt="Opções de conta: convidado (padrão), conta Kick (opcional) e seu próprio app de desenvolvedor (avançado), além de como o login do Kick funciona numa janela separada." src="docs/gorseller/hesap-koyu.png" width="100%">
</picture>

### 1. Sem conta (padrão)

Não há nada para configurar. Navegar, buscar, assistir, ler o chat, os favoritos locais e todas as configurações
funcionam sem conta. Neste nível, nenhum dado de sessão é guardado no seu computador.

### 2. Entrar com a sua conta Kick

**O que acrescenta:** escrever no chat, sua lista de seguidos do Kick, seguir / deixar de seguir no Kick.

**Como funciona:**

- Ao clicar em **Entrar com sua conta Kick**, a página de login real do Kick abre numa janela separada. Você digita a
  sua senha e o código de verificação em duas etapas diretamente no Kick.
- Depois do login, essa janela e o processo de navegador por trás dela são totalmente encerrados.
- O app recebe apenas a chave de sessão que o Kick emite após o login. Ela fica guardada de forma criptografada no
  Gerenciador de Credenciais do Windows.
- Ao clicar em **Sair**, a chave de sessão, os cookies da janela de login e a cópia local da sua lista de seguidos são
  apagados.

### 3. Seu próprio app de desenvolvedor (avançado)

A maioria dos usuários não precisa disso. Se você criou o seu próprio app de desenvolvedor no Kick, pode informar os
dados dele para carregar as listas pela API oficial do Kick e entrar via OAuth oficial.

1. Crie um app de desenvolvedor no Kick e use este URL de redirecionamento:
   `http://localhost:53682/callback`
2. No RustKicket, abra **Configurações → Conta**, expanda a seção **Avançado** e informe o seu **Client ID** e o seu
   **Client Secret**.

| Detalhe | Valor |
|---|---|
| Método de login | OAuth 2.1 (Authorization Code + PKCE) |
| Permissões solicitadas | `user:read`, `chat:write` |
| Client Secret | Guardado no Gerenciador de Credenciais do Windows; nunca gravado no arquivo de configurações nem nos logs |
| Token de acesso | Só na memória; o token de atualização fica no Gerenciador de Credenciais |

Você pode remover esses dados a qualquer momento em **Configurações → Conta**; o app volta a funcionar sem conta.

## Privacidade e segurança

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/gizlilik-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/gizlilik-acik.png">
  <img alt="Privacidade e segurança: o RustKicket só se conecta aos servidores do Kick, sem análises, anúncios, relatórios de falhas ou rastreadores, e os testes de privacidade verificam isso em cada execução." src="docs/gorseller/gizlilik-koyu.png" width="100%">
</picture>

- **Sem telemetria.** Sem análises, relatórios de falhas, anúncios ou código de rastreamento. Cada execução de
  `cargo test` verifica as dependências e todos os endereços de rede do código-fonte
  ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Só o Kick.** O app só se conecta aos servidores do Kick (incluindo os servidores de vídeo e de imagens). A única exceção é a verificação de atualizações: ela pede ao GitHub o número e as notas da versão mais recente, não envia nada sobre você, roda no máximo uma vez por dia e pode ser desativada em Configurações → Sobre.
- **Sem senhas.** O login acontece na própria página do Kick, num processo separado.
- **Segredos protegidos.** As chaves de sessão e o Client Secret ficam guardados apenas no Gerenciador de Credenciais
  do Windows; nunca são gravados no arquivo de configurações, nos logs ou em mensagens de erro.
- **As proteções de acesso são respeitadas.** Não há nenhuma tentativa de contornar as proteções antibot ou de acesso
  do Kick (Cloudflare, Kasada). As ações protegidas são feitas na própria página do Kick.
- **Sem chaves embutidas.** O código-fonte não contém chaves de API. Os dados do seu app de desenvolvedor ficam no seu
  computador.

Se encontrar um problema de segurança, informe-o em particular ao dono do repositório em vez de abrir uma issue
pública.

### Onde os dados ficam guardados?

| Local | Conteúdo |
|---|---|
| `%APPDATA%\RustKicket` | Configurações e banco de dados local (favoritos, cópia local da lista de seguidos) |
| `%APPDATA%\RustKicket\gunlukler` | Logs (últimos 7 dias) e `cokme.log` (log de falhas) |
| `%LOCALAPPDATA%\RustKicket` | Cache de imagens (até 40 MB) |
| Gerenciador de Credenciais do Windows | Entradas chamadas `RustKicket/…`: chave de sessão, Client Secret (só se for usado) |

> [!TIP]
> Você pode anexar um arquivo de log ao relatar um bug. Dê uma olhada antes de compartilhar: ele contém os nomes dos
> canais que você assistiu.

### Configuração avançada

Alguns endereços internos do site do Kick podem mudar sem aviso. Se isso acontecer, eles podem ser atualizados sem
recompilar o app usando um arquivo `%APPDATA%\RustKicket\uclar.json`. O arquivo é opcional; basta escrever os campos
que mudam, e endereços fora do Kick são ignorados:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Compilar a partir do código-fonte

**Requisitos:** Rust (MSVC), Visual Studio Build Tools (C++) e os arquivos de desenvolvimento do GStreamer.
Este script instala o que estiver faltando:

```powershell
.\araclar\gelistirme-ortami-kur.ps1
```

| Comando | O que faz |
|---|---|
| `cargo run` | Executa a versão de desenvolvimento |
| `cargo test` | Testes unitários e verificação de privacidade |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Versão sem vídeo (não precisa do GStreamer) |
| `.\araclar\derle.ps1 -Test -Paket` | Testes + compilação + pacote de distribuição (`dagitim\*.zip`) |

A documentação para desenvolvedores e os comentários do código-fonte estão em turco.
Mais: [docs/GELISTIRME.md](docs/GELISTIRME.md) · Estrutura do código: [docs/MIMARI.md](docs/MIMARI.md) ·
Contribuir: [CONTRIBUTING.md](CONTRIBUTING.md) · Alterações: [CHANGELOG.md](CHANGELOG.md)

### Estrutura do projeto

```
app/        Aplicativo principal (src: código, tests: testes, assets: fontes e ícone)
giris/      Assistente da janela de login (programa separado; só roda durante o login)
araclar/    Scripts de compilação, empacotamento e medição
docs/       Documentação e resultados de testes
```

## Licença

O código-fonte é licenciado sob [MIT](LICENSE). Os componentes incluídos (GStreamer, FFmpeg, fontes e outros) seguem as
suas próprias licenças: [docs/UCUNCU-TARAF-LISANSLAR.md](docs/UCUNCU-TARAF-LISANSLAR.md).
