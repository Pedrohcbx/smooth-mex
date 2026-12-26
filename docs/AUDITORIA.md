# Auditoria do código

Leitura de todo o código em `crates/` e dos arquivos em `.github/workflows/`, feita em 25/12/2026 no commit `7815378`,
**antes** das mudanças da fase 1. Os números de linha valem para esse commit; a coluna "Fase 1" diz o que muda depois.
Os caminhos começam em `crates/`.

## Resultado

Não encontrei nada malicioso nem suspeito: nenhuma telemetria, nenhum envio de dados, nenhum trecho ofuscado, nenhuma
injeção em outros programas, nenhum driver e nenhum pedido automático de administrador.

O que merece atenção:

| # | Ponto | Risco | Fase 1 |
|---|---|---|---|
| 1 | O programa baixava e trocava o próprio `.exe` (`shell/src/update.rs`) | Quem controlasse a conta do projeto original controlaria o seu PC | Removido |
| 2 | O guarda que devolve a barra é o mesmo `smooth.exe` (`shell/src/guard.rs:17`) | Se o Defender derruba um, derruba os dois, e ninguém devolve a barra. Foi o que aconteceu com a 0.4.1 | `restaurar-barra.cmd`, que não depende dele |
| 3 | Códigos de login das notificações iam para o histórico, em texto puro, em `stash.json` | Outro programa do seu usuário pode ler | Não são mais guardados; os antigos são apagados ao abrir |
| 4 | Endereços privados de agenda (`.ics`) em texto puro no `config.toml` | Quem tem o endereço lê a sua agenda | Protegidos com DPAPI, com migração |
| 5 | O histórico do que você copia fica em texto puro em `stash.json` e na pasta `stash` | Idem ao item 3 | Continua em texto puro; ganha limite de idade e "apagar tudo" |
| 6 | As cópias das agendas em `calendars\*.ics` ficam em texto puro | Mostram os compromissos, não o endereço | Não muda |
| 7 | Um `config.broken.toml` antigo pode ter endereços de agenda em texto puro (`core/src/config.rs:400`) | Idem ao item 4 | Apague-o à mão, se existir |
| 8 | Um endereço `https` que você adicionar em "Limites de IA" fica em texto puro no `config.toml` | Se o endereço tiver uma chave dentro dele, ela fica exposta | Não muda; não use endereços com chave |
| 9 | A interface é visível para leitores de tela (`shell/src/uia.rs`) | Um programa do seu usuário pode ler os textos dos painéis. A senha do Wi-Fi não é exposta | Não muda; é acessibilidade |

`cargo audit` 0.23.0, base de avisos de 24/12/2026 (1691 avisos): 44 dependências, **0 vulnerabilidades, 0 avisos**.
O resultado vale para aquela data; o comando pode ser repetido a qualquer momento.

## Rede

Só há um lugar que abre conexão: `platform/src/web.rs:39-85` (WinHTTP). Faz apenas `GET`, apenas `https`, com limite de
8 MB, e se identifica como `Smooth/<versão>`.

| Endereço | Onde | Quando | Fase 1 |
|---|---|---|---|
| `api.github.com` (versão nova) | `shell/src/update.rs:57` | 40 s depois de abrir, depois a cada 6 h | Removido |
| download da versão | `shell/src/update.rs:85` | ao atualizar | Removido |
| comando `gh` | `shell/src/update.rs:49` | junto com a busca, se instalado | Removido |
| `api.open-meteo.com` | `shell/src/jobs.rs:292` | clima ligado, a cada 30 min | Igual |
| `geocoding-api.open-meteo.com` | `shell/src/jobs.rs:300` | ao procurar uma cidade | Igual |
| endereços `.ics` que você adicionar | `shell/src/jobs.rs:314` | a cada 30 min | Igual |
| `github.com/users/<usuário>/contributions` | `shell/src/jobs.rs:334` | se você informar um usuário, a cada 60 min | Igual |
| fontes de limite que você configurar | `shell/src/jobs.rs:392` | só `https` e só se configuradas | Igual |

`platform/examples/probe.rs:138` também consulta `open-meteo`, mas é uma ferramenta de desenvolvimento e não entra no
`.exe`. `platform/src/stats.rs:131` cita `1.1.1.1` só para perguntar ao Windows qual placa de rede está em uso; nada é
enviado. `shell/src/install.rs:143` faz `ping 127.0.0.1` só como espera. Pesquisas na web, mapas e links
(`core/src/search.rs:89-116`, `core/src/config.rs:67-70`, `shell/src/views/widgets.rs:394`) abrem no seu navegador, quando
você clica.

**Depois da fase 1:** o `atualizar-smooth.cmd` acessa `github.com` e `release-assets.githubusercontent.com`, só quando você o abre, para
baixar a última versão deste fork. O `smooth.exe` não baixa nada.

**Com a tela de atualização:** o `smooth.exe` consulta `api.github.com/repos/Pedrohcbx/smooth-mex/releases` (`shell/src/jobs.rs`, `releases`),
40 s depois de abrir e a cada 24 h, para avisar que há versão nova e listar as publicadas. Vem ligado e desliga em *Settings → Updates*. O pedido não
leva nome, conta nem identificador, só a versão do Smooth (`User-Agent`), e o GitHub vê o endereço IP, como em qualquer site. O botão abre o
`atualizar-smooth.cmd` pelo Windows, com os avisos de sempre; quem baixa, confere e troca é ele.

**Curtir no Spotify:** só depois de conectar em *Configurações → Clima e contas* e só com um clique no coração. `shell/src/spotify.rs` abre o
navegador em `accounts.spotify.com`, espera a volta em `127.0.0.1` numa porta livre por no máximo 5 minutos e fecha a porta em seguida. Depois usa `POST`
em `accounts.spotify.com/api/token` e `GET`, `PUT` e `DELETE` em `api.spotify.com`, sempre por `https`. O fluxo é OAuth com PKCE, sem client secret,
e pede só `user-read-currently-playing` e `user-library-modify`. O refresh token fica em `spotify.txt`, protegido por DPAPI; o access token fica só na
memória. Com cabeçalho de autorização, `platform/src/web.rs` não segue redirecionamentos.

## Arquivos

Os dados ficam em `%LOCALAPPDATA%\Smooth` (`platform/src/util.rs:39`; `SMOOTH_HOME` muda o lugar).

| O quê | Onde |
|---|---|
| Lê `config.toml`, `todos`, `events`, `stash.json`, `screen.json` | `shell/src/app.rs:218-231` |
| Grava os mesmos, pelo arquivo temporário e troca | `shell/src/app.rs:1891-1900`, `core/src/store.rs:22-38` |
| `timer.json`, só durante uma atualização (removido na fase 1) | `shell/src/app.rs:1720` |
| Relatório de falha `crash.txt`, sem envio | `shell/src/main.rs:110` |
| Imagens do histórico | `shell/src/jobs.rs:167-181`, `shell/src/clips.rs:109-112`, `:237` |
| Cópias das agendas em `calendars` | `shell/src/jobs.rs:309-319` |
| Estado original da barra em `taskbar.txt` | `platform/src/taskbar.rs:21`, `:94`, `:139`, `:156` |
| Instalação: copia o `.exe` para os seus programas e cria um atalho | `shell/src/install.rs:77-78` |
| Desinstalação: apaga o `.exe`, os dados e o atalho | `shell/src/install.rs:129-147` |
| Hooks do Claude Code em `~/.claude/settings.json`, só se você ligar o aviso, com cópia antes; desligar remove | `core/src/claude.rs`, `shell/src/install.rs` |
| `~/.claude/settings.json`, só se você pedir, com cópia antes | `shell/src/install.rs:167-228` |
| Lê uso do Claude, Codex e T3 | `shell/src/jobs.rs:345`, `:361`, `:424-437`, `platform/src/agents.rs:11-58` |
| Lê a lista de jogos da Steam | `platform/src/apps.rs:183-200`, `:294` |
| Lê os documentos recentes | `platform/src/apps.rs:369-371` |
| Lê o papel de parede | `platform/src/wallpaper.rs:41`, `:91-100` |
| Pergunta ao índice de busca do Windows | `platform/src/files.rs:16` |
| Grava imagens, só com `--render` | `shell/src/render.rs:234`, `:318` |

## Registro

Escreve apenas no seu usuário (`HKCU`), nunca em `HKLM`.

| O quê | Onde |
|---|---|
| Iniciar com o Windows (`Run`, `StartupApproved\Run`) | `shell/src/install.rs:39-43` |
| Entrada em "Aplicativos instalados" | `shell/src/install.rs:91-114`, `:133` |
| Lê formato de hora, idioma, tema | `platform/src/util.rs:150-153` |
| Lê a lista de programas instalados | `platform/src/apps.rs:120-122` |
| Lê a Steam, os programas da Store e os fixados na barra | `platform/src/apps.rs:181`, `:281-291`, `:321` |
| Lê quem está usando microfone e câmera | `platform/src/privacy.rs:19-52` |
| Espera mudanças, sem consultar o tempo todo | `platform/src/apps.rs:424-502`, `platform/src/privacy.rs:58` |

Iniciar com o Windows **já vem desligado**: só o botão nas configurações liga. Instalar apenas corrige o caminho de uma
entrada que já existe.

## Teclado e mouse

| O quê | Onde |
|---|---|
| Gancho de teclado do modo completo (Win, Alt+Tab, Win+V) | `platform/src/keys.rs:295` |
| Atalho do microfone (depois da auditoria): `RegisterHotKey`, em que o próprio Windows avisa. Sem gancho, continua valendo durante jogos | `shell/src/win.rs` |
| Envia uma tecla neutra, para o menu do Windows não abrir | `platform/src/keys.rs:225` |
| Envia Ctrl+V quando você escolhe algo no Win+V | `platform/src/keys.rs:235` |
| Pergunta se uma tecla está pressionada | `platform/src/keys.rs:240-251`, `platform/src/util.rs:212` |
| Movimento vazio do mouse, para poder trazer janelas à frente | `platform/src/util.rs:241` |
| Conta-gotas: lê a cor de um ponto, com ganchos só enquanto está aberto | `shell/src/pick.rs:39`, `:84` |
| Une a fila de entrada de linhas de execução do próprio programa | `shell/src/take.rs:58-61` |

O gancho reconhece atalhos; não guarda nem envia o que você digita. Ele sai enquanto há um jogo em tela cheia e não existe no
`--try`.

## Área de transferência

`platform/src/clipboard.rs`: abre em `:25`, escuta em `:53`, lê em `:71`, `:117` e `:121`, grava em `:206`.

O histórico ignora o que vem marcado com `ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore` ou
`CanIncludeInClipboardHistory = 0`, que são as marcas que gerenciadores de senha usam. Isso não muda. Atenção: uma senha
copiada de um programa que **não** a marca (um bloco de notas, por exemplo) entra no histórico como qualquer texto.

## Notificações

| O quê | Onde |
|---|---|
| API oficial do Windows (`UserNotificationListener`), consultada a cada 1,5 s | `platform/src/notify.rs:92` |
| Se ela não estiver disponível, lê o banco de notificações do Windows, só para leitura | `platform/src/notify.rs:45` |
| Reconhece códigos de login no texto | `core/src/codes.rs`, `shell/src/app.rs:1626` |

Imagens de notificação que estão na internet não são baixadas; só arquivos locais são usados (`core/src/toast.rs`).

## Processos

| O quê | Onde |
|---|---|
| Consulta nome e uso de outros programas | `platform/src/stats.rs:90`, `platform/src/util.rs:257`, `platform/src/wins.rs:107`, `:330` |
| Encerra um programa, só quando você pede | `platform/src/wins.rs:321-322` |
| O guarda espera o Smooth terminar | `shell/src/guard.rs:32`, `:97` |
| Inicia a si mesmo: guarda, reinício depois de falha, faixa da barra | `shell/src/guard.rs:17`, `:55`, `platform/src/taskbar.rs:221` |
| Instalação, desinstalação e linha do Claude | `shell/src/install.rs:101`, `:144`, `:260` |
| Atualização (removida na fase 1) | `shell/src/update.rs:49`, `:116`, `:126`, `:161` |
| Abre programas; como administrador só se você escolher isso no menu | `platform/src/util.rs:225`, `:231` |
| Desligar, reiniciar, sair, suspender, quando você pede | `platform/src/util.rs:312-340` |

Não há `WriteProcessMemory`, `CreateRemoteThread`, `VirtualAllocEx` nem DLL carregada em outro programa.

## Bancos de outros programas

Todos abertos só para leitura, com o SQLite do próprio Windows (`platform/src/sqlite.rs:8`, `:30`):

- `wpndatabase.db`, as notificações do Windows (`platform/src/notify.rs:45`);
- `statev2.sqlite`, do T3 Code: só títulos e estados das conversas (`platform/src/agents.rs`).

## Janelas, barra e aparelhos

- Eventos de janela fora do processo dos outros (`platform/src/wins.rs:475`, `:489`; `shell/src/win.rs:244`).
- Uma janela `Shell_TrayWnd` própria recebe os ícones de segundo plano e repassa as mensagens à do Windows
  (`platform/src/tray.rs`). A do Windows é escondida, nunca destruída.
- Funções não documentadas da Microsoft: miniaturas de janela (`compose/src/thumbs.rs:17`) e troca da saída de som
  (`IPolicyConfig`). Podem deixar de funcionar com uma atualização do Windows.
- `powrprof.dll` é carregada só da pasta do sistema (`platform/src/power.rs:45`).
- Do som que toca, só o volume é medido, para a animação. Nada é gravado. O microfone não é aberto.
- Brilho do monitor, Wi-Fi, Bluetooth e desinstalação de programas: quando você usa o controle.
- O manifesto pede `asInvoker`: roda com as permissões do seu usuário.

## Workflows

| Arquivo | Achado | Fase 1 |
|---|---|---|
| `ci.yml` | Só leitura do repositório. As três actions são oficiais do GitHub, mas eram fixadas por etiqueta (`v4`), que pode mudar | Fixadas por hash, roda nas branches das fases, publica o SHA-256 |
| `release.yml` | Publica uma versão a cada etiqueta `v*`, com permissão de escrita | Apagado. Voltou depois com o atualizador: só roda à mão, e só a etapa que publica pode escrever |

## Base do fork

A base confere: `be7aef9` (0.4.1) está no histórico. O fork tem 9 commits a mais, todos vindos do projeto original, com
20 arquivos, 671 linhas a mais e 119 a menos. Li a diferença inteira: nada suspeito e nenhum acesso novo à rede.
Eles ficam.

| Commit | O que faz | Acesso novo |
|---|---|---|
| `1179883` | A linha inteira de um botão liga/desliga acende | |
| `8f6d907` | Ignora janelas que deixam o clique passar | |
| `76023b3` | O print voa para a pílula uma vez só | |
| `fd52037` | Percebe programas instalados ou removidos | Espera mudanças em pastas do menu Iniciar, da Steam e em três chaves do registro. Só lê nomes |
| `9c714f1` | A barra volta sobre janelas maximizadas sem título | |
| `27523e4` | Ao trocar de aba, só a lista muda | |
| `89d5f12` | A amostra de cor continua visível quando a barra some | |
| `213743d` | Não mostra o brilho de outro monitor | |
| `7815378` | Separa os perfis de um navegador | |

## O que esta auditoria não prova

Foi uma leitura, não uma execução: o comportamento no Windows só fica provado com os seus testes. Também não li o código
das 44 dependências; delas, conferi a lista de vulnerabilidades conhecidas.
