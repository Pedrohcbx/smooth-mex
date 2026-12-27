# O iPhone e o Smooth

Vem desligado. O iPhone fala com o PC pelos **Atalhos** da Apple e pela sua rede **Tailscale**. Não há app para instalar no iPhone além do Tailscale.

> O pareamento funcionou com um iPhone de verdade. O resto ainda só passou nos testes automáticos do servidor. Os nomes das ações dos Atalhos podem mudar um pouco
> conforme a versão do iOS.

## O que dá e o que não dá

| Você quer | Dá? |
|---|---|
| Parear uma vez e funcionar sempre | Sim, sempre que o PC estiver ligado, com você conectado no Windows, e o Tailscale ativo nos dois |
| Mandar fotos, arquivos e textos para o PC | Sim, pelo menu Compartilhar |
| Buscar no iPhone o último texto copiado no PC | Sim, com um toque |
| Área de transferência igual nos dois, sozinha | Não. O iOS não deixa um atalho rodar assim em segundo plano |
| Buscar uma imagem copiada no PC | Não direto. Salve-a na pasta `To iPhone` |
| Trocar a música do PC | Sim |
| Bateria do iPhone no PC | Sim, por uma automação. É o valor da última vez, não ao vivo |
| Notificações do iPhone | Pelo Vincular ao Celular, da Microsoft (veja o fim da página) |
| Desligar, reiniciar, suspender, bloquear | Sim, com permissão separada |
| Ligar o PC desligado | Só com Wake-on-LAN e um app próprio para isso (veja abaixo) |

## Por que só pelo Tailscale

O pedido era cifrar também a rede de casa. Os Atalhos não aceitam um certificado feito em casa sem instalar um perfil no iPhone, e com HTTP simples
qualquer aparelho na rede poderia copiar a chave. O Tailscale já cifra tudo de ponta a ponta, em casa e fora, e em casa liga os dois aparelhos
direto. Então o Smooth escuta **só** no endereço Tailscale do PC. Na rede de casa e na internet não há nada escutando, e nenhuma porta precisa ser aberta no roteador.

## Preparar

1. Instale o Node.js 26 LTS (nodejs.org) e o Tailscale (tailscale.com) no PC. No iPhone, instale o Tailscale pela App Store. Entre com a mesma conta nos dois.
2. No Smooth, em *Settings → Weather and accounts → iPhone*, ligue **Let an iPhone in**.
3. Se o Windows perguntar se o Node.js pode usar a rede, permita só em **redes privadas**. Se você cancelar, o Windows cria uma regra que bloqueia, e o iPhone não conecta.
4. Crie o atalho abaixo no iPhone.

### Atalho “Smooth: parear”

Os nomes das ações estão em português e, entre parênteses, em inglês.

1. **Escanear QR Code** (*Scan QR/Barcode*).
2. **Texto** (*Text*), só com a variável *QR/Barcodes*. Sem esta ação, a seguinte pode sair vazia, e o atalho para com
   *couldn't convert from Rich Text to URL*.
3. **Obter Dicionário da Entrada** (*Get Dictionary from Input*), lendo do **Texto**, não do QR.
4. **Obter Conteúdo do URL** (*Get Contents of URL*), com o URL `[Valor de url no Dicionário]/pair`:
   - Método (*Method*) `POST`;
   - Cabeçalho (*Headers*) `X-Smooth-Code`: `[Valor de code no Dicionário]`;
   - Corpo (*Request Body*) `JSON`, com o campo de texto `name`: o nome do seu iPhone.
5. **Salvar Arquivo** (*Save File*) `smooth.json` na pasta Atalhos (*Shortcuts*), sem perguntar onde (*Ask Where to Save*) e substituindo o anterior
   (*Overwrite If File Exists*).

Para usar um valor do dicionário, ponha a variável *Dicionário* no campo, toque nela e escreva a chave (`url`, `code` ou `auth`).

No Smooth, clique em **Show code** e rode o atalho. O PC avisa *Pareado* (*Is paired now*). O código vale uma vez, por cinco minutos.

O arquivo `smooth.json` guarda a chave do iPhone. Não o compartilhe. Se perder o aparelho, clique em **Remove** no Smooth: a chave deixa de valer na hora.

## Os atalhos

Todos começam com estas ações:

1. **Obter Arquivo da Pasta** (*Get File from Folder*): `smooth.json`, da pasta Atalhos.
2. **Obter Dicionário da Entrada** (*Get Dictionary from Input*), lendo do Arquivo. Se der o erro de *Rich Text*, ponha um **Texto** entre as duas,
   como no pareamento.
3. **Obter Conteúdo do URL** (*Get Contents of URL*), com o URL `[url]` seguido do caminho abaixo e o cabeçalho `Authorization` com o valor `[auth]`,
   sem mais nada. A chave vai sempre no cabeçalho, nunca no URL.

Comece pelo *Testar*, e duplique-o para fazer os outros.

| Atalho | Método e caminho | O que mais |
|---|---|---|
| Testar | `GET /hello` | Mostre o resultado (*Show Content*): *Conectado ao Smooth* |
| Enviar ao PC | `POST /file` | Ligue *Mostrar na Folha de Compartilhamento* (*Show in Share Sheet*). Ponha a ação 3 dentro de *Repetir com Cada* (*Repeat with Each*), com a entrada do atalho (*Shortcut Input*). Corpo `Formulário` (*Form*), campo `file` do tipo **Arquivo** (*File*): o *Item Repetido* (*Repeat Item*) |
| Texto para o PC | `POST /clip` | Corpo `JSON`, campo `text`: a *Área de Transferência* ou a entrada do atalho |
| Texto do PC | `GET /clip` | Depois, *Copiar para a Área de Transferência* |
| Arquivo do PC | `GET /file` | Traz o arquivo mais novo da pasta `To iPhone`. Depois, *Salvar Arquivo* ou *Compartilhar* |
| Música | `POST /music/toggle`, `/music/next`, `/music/previous` | |
| Bateria | `POST /battery` | Corpo `JSON`, campo `level`: o resultado de *Obter Nível da Bateria* |
| Energia | `POST /power/lock`, `/power/sleep`, `/power/restart`, `/power/shut-down`, `/power/cancel` | Ligue antes **It may switch this PC off** |

Ponha-os na Tela de Início, ou em *Ajustes → Acessibilidade → Toque → Tocar Atrás*. Para a bateria, crie nos Atalhos uma automação de *Nível da Bateria* ou
*Carregador*, com *Executar Imediatamente*.

## No PC

- **Arquivos** vão para `Downloads\iPhone`, ou para a pasta que você escolher. Um nome repetido vira `foto (2).jpg`. O limite é 4 GB por envio, e sempre sobram 5 GB no disco.
- O Smooth nunca abre o que chega. O Windows trata esses arquivos como baixados da internet e pergunta antes de executar um programa.
- **Textos** vão para a área de transferência, até cerca de 60 KB.
- **Suspender, reiniciar e desligar** mostram uma contagem de 30 segundos na pílula, com **Cancel**. `/power/cancel` também cancela pelo iPhone. Em um jogo
  em tela cheia a barra fica escondida; cancele pelo iPhone. Bloquear é na hora, porque nada se perde.
- Desligar é como pelo menu Iniciar: um programa com trabalho não salvo pode segurar o desligamento.
- **What it did** abre `iphone.log`, com horário, aparelho e tipo da ação. Nunca o conteúdo nem nomes de arquivos.

## A segurança

- Só existem as ações da tabela. Não há comando livre.
- A chave tem 256 bits, uma por aparelho. O PC guarda só o hash, protegido com DPAPI.
- Dez chaves erradas em dez minutos bloqueiam aquele endereço por até dez minutos. O máximo é 120 pedidos por minuto.
- Páginas da internet não conseguem usar o servidor: pedidos vindos de um site são recusados.
- O companheiro só pode escrever na pasta dos arquivos, e o Node.js impede o resto. Um disco inteiro ou a sua pasta de usuário não podem ser escolhidos.
- Quem usa a sua conta Tailscale chega até a porta, mas sem a chave não passa.

## Ligar o PC: Wake-on-LAN

Um PC desligado não responde sozinho, nem ao Smooth. Quem o acorda é a placa de rede, com um sinal enviado por outro aparelho na mesma rede.

1. **Cabo de rede.** Por Wi-Fi quase nunca funciona com o PC desligado.
2. **BIOS** (na MSI B550M, tecla `Del` ao ligar, modo avançado): em *Settings → Advanced → Wake Up Event Setup*, ligue *Resume By PCI-E/Networking Device*. Em
   *Power Management Setup*, deixe *ErP Ready* desligado. Os nomes mudam um pouco entre versões.
3. **Windows**, no *Gerenciador de Dispositivos*, na placa de rede com fio: em *Gerenciamento de Energia*, marque *Permitir que este dispositivo acione o
   computador* e *Somente permitir que um pacote mágico…*. Em *Avançado*, ligue *Wake on Magic Packet*.
4. Se não acordar depois de desligado, desative a *Inicialização rápida* em *Opções de Energia → Escolher a função dos botões de energia*.
5. Anote o endereço físico (MAC) da placa com fio, com `getmac /v`.
6. **Em casa:** use um app de Wake-on-LAN no iPhone, com esse endereço.
7. **Fora de casa:** precisa haver um aparelho sempre ligado na sua rede (um Raspberry Pi, por exemplo) com Tailscale, para mandar o sinal por você. Não abra porta no roteador.

Depois de ligar, o PC para na tela de entrada. O Smooth só volta a responder quando você entrar no Windows.

## Notificações do iPhone

O caminho simples é o **Vincular ao Celular** (*Phone Link*), que já vem no Windows 11 e aceita iPhone por Bluetooth. Ele cria notificações normais do
Windows, e a pílula mostra essas. Falta ver no seu PC como ficam o nome e o ícone.

Para isso existe um programa separado, `iphone-teste.exe`, no artefato `iphone-teste` do Actions. Ele não muda nada e não mostra nomes nem textos:

- `iphone-teste.exe avisos` mostra a estrutura das notificações do Vincular ao Celular, com as palavras trocadas pelo tamanho delas. Deixe uma ou duas na central antes.
- `iphone-teste.exe` testa se o Windows deixa um programa comum usar os serviços Bluetooth da Apple: ANCS (notificações), AMS (música) e bateria.

O segundo é o protótipo do caminho próprio. **Nada dele está no Smooth.** Os serviços da Apple exigem um pareamento Bluetooth LE autorizado, e o Windows pode não
oferecer isso a um programa comum. O resultado no seu PC decide.
