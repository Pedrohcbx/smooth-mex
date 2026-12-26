# Roteiros de teste

## Por onde começar

Não é preciso fazer tudo de uma vez. Esta é a ordem que encontra os problemas maiores primeiro. Cada item leva à seção com o mesmo nome.

1. Guarde uma cópia de `%LOCALAPPDATA%\Smooth\config.toml` e deixe o [RECUPERAR.md](RECUPERAR.md) aberto no celular.
2. No Windows Sandbox, abra a versão de teste em modo completo, veja se a barra aparece e saia: a barra do Windows tem de voltar.
3. No seu PC, com o Smooth instalado fechado, rode `.\smooth.exe --try` na pasta da versão de teste. Suas ilhas devem estar onde estavam.
4. Ainda com `--try`, faça o que mexe em tudo: **organizar a barra na tela**, **tamanho e ilha de música fechada**, **arranjos** e **encaixar janelas**.
5. Depois a ilha do topo: **recursos sempre à vista**, **foco e lembretes**, **prateleira de arquivos** e **aviso do Claude Code**.
6. Em modo completo, use por um dia. Teste ali o que só existe nele: o **microfone**, a faixa da barra e um jogo com o Vanguard.
7. Por último, o que precisa de conta ou de instalação: **Spotify**, **companheiro em Node.js** e **o Claude vê o estado do PC**.

Para cada problema, anote a seção, o número do passo e o que apareceu; um print ajuda. **Se o Defender acusar algo, pare** e não crie exceção.
As partes mais antigas citam as configurações em inglês. Em português, elas estão no mesmo lugar.

## Fase 2: encaixar janelas

No seu PC, primeiro com `--try`. Desligue antes o painel do Windows: em *Configurações → Geral* do Smooth, em **O Windows também mostra os formatos dele**,
clique em **Abrir** e, em **Ajustar janelas**, desmarque a opção que mostra os layouts ao arrastar uma janela para o topo. Reabra as configurações: o aviso some.

1. Arraste o Bloco de Notas pelo título até perto do topo: a ilha da música sai e aparece um painel com seis formatos.
2. Passe por cima das partes: a parte acende e um contorno mostra onde a janela vai ficar. Solte: ela ocupa exatamente aquela área, sem fresta.
3. Repita com o navegador, o Explorador de Arquivos, o Discord e o Spotify, e com uma janela que estava maximizada.
4. Leve a janela até o topo e desça de novo sem soltar: o painel some, a ilha volta e nada acontece.
5. Encoste no limite do topo e solte fora do painel: a janela maximiza, como sempre.
6. Aperte **Esc** no meio do arraste: a janela volta para onde estava.
7. Mude o tamanho de uma janela puxando a borda de cima até o topo: o painel **não** aparece.
8. Com dois monitores, de preferência com escalas diferentes, encaixe em cada um.
9. Arraste uma janela aberta como administrador, como o Gerenciador de Tarefas: ela fica onde foi solta, e a pílula explica.
10. Desligue **Encaixar janelas** nas configurações: o painel não aparece mais.
## Fase 6: iPhone

O Sandbox **não** testa Bluetooth, Vincular ao Celular, Tailscale com o seu iPhone, suspender nem Wake-on-LAN. Nele, veja só se a seção *iPhone* abre e
pede o Node.js. O resto é no seu PC, primeiro com `--try`, seguindo `docs/IPHONE.md`.

1. Ligue **Let an iPhone in** com o Tailscale desligado: deve dizer que não está conectado. Ligue o Tailscale: em até um minuto aparece **Show code**.
2. Pareie e rode o atalho *Testar*. Depois rode-o com o Wi-Fi do iPhone desligado, para ver fora da rede de casa.
3. Envie duas vezes a mesma foto: a segunda vira `(2)`. Envie um vídeo grande. Busque um arquivo da pasta `To iPhone`.
4. Mande um texto e busque outro. Copie uma imagem no PC e busque: deve dizer que não é um texto.
5. Troque a música e mande a bateria: ela aparece em *Quick settings → Bluetooth*.
6. Com **It may switch this PC off** desligado, peça para suspender: deve ser recusado. Ligue, salve tudo, peça para **suspender** e cancele no PC. Repita e cancele pelo iPhone.
7. Clique em **Remove** e rode *Testar*: deve dizer que não está pareado. Abra **What it did** e confira que não há conteúdo.
8. Com o Vincular ao Celular pareado, receba uma mensagem e veja a pílula. Rode `iphone-teste.exe avisos` e `iphone-teste.exe` e me mande o que aparecer.

## Aviso do Claude Code

No seu PC, primeiro com `.\smooth.exe --try`. Se o Defender acusar, pare.

1. Em *Configurações → Notificações → Claude Code*, escolha **Também ao concluir**. O Smooth guarda uma cópia em
   `%USERPROFILE%\.claude\settings.json.before-smooth`, se ainda não houver uma.
2. Abra uma sessão nova do Claude Code, peça algo curto e vá para outra janela. Ao terminar, a ilha do topo mostra por alguns segundos o nome da
   pasta e **Concluído**, mesmo sem música.
3. Clique no aviso: a janela do Claude Code vem para a frente.
4. Peça algo que precise de permissão e troque de janela. Uns seis segundos depois a ilha avisa, e o aviso fica. Volte à janela dele: some.
5. Peça "me faça uma pergunta com opções" e troque de janela: vem um aviso de pergunta, uma vez só. Clique no **X**: some sem abrir nada.
6. Fique olhando para a janela do Claude Code até ele terminar: não deve vir aviso.
7. Ligue **Não perturbe**: não deve vir aviso. Desligue.
8. Escolha **Desligado** e abra o `settings.json`: não deve sobrar nada com `--claude-hook`, e o resto deve estar como antes.

## Fase 7: o Claude vê o estado do PC

No Sandbox dá para ver só os arquivos sendo criados e apagados. O resto é no seu PC, com Node.js 26.

1. Em *Settings → Weather and accounts → Claude*, ligue **Let Claude look at this computer**. Em cerca de um minuto aparecem `now.json` e
   `history.jsonl` em `%LOCALAPPDATA%\Smooth\claude`. Abra os dois no Bloco de Notas e confira que não há nada pessoal além de nomes de programas.
2. Em **Claude Code**, clique em **Copy**, cole no Prompt de Comando e aperte Enter. Abra o Claude Code e pergunte "como está meu PC?".
3. Compare a resposta com o Gerenciador de Tarefas. O uso é a média do último minuto.
4. Peça "feche o programa que mais usa memória": pelo Smooth ele não consegue, porque só há ferramentas de leitura.
5. Saia do Smooth, espere quatro minutos e pergunte de novo: ele deve dizer que o Smooth não está aberto.
6. Desligue a opção: a pasta `claude` some.

## Fase 4: companheiro em Node.js

O Sandbox serve para quase tudo aqui; só não vem com Node, então comece por ele sem instalar nada.

1. Em *Settings → Weather and accounts → Companion*, ligue **Try the companion**. Sem Node, aparece o aviso com o link, e o resto do Smooth segue normal.
2. Instale o Node.js 26 LTS pelo instalador de nodejs.org. Desligue e ligue a opção: deve aparecer **Connected**.
3. Clique em **Ask**: aparece a hora.
4. No Gerenciador de Tarefas, finalize o processo **Node.js**: aparece "Disconnected" e ele volta em cerca de 1 segundo. Repita: 5 segundos, depois
   30. Na quarta vez ele para e espera **Try again**.
5. Desligue a opção: o processo Node.js some. Ligue de novo e saia do Smooth: ele também some.
6. Renomeie a pasta `companion` e ligue a opção: o aviso fala da pasta. Devolva o nome.

Se o Defender acusar algo, pare e guarde o nome da detecção.

## Recursos sempre à vista na ilha do topo

Antes de tudo, saia do Smooth que já está aberto: botão direito na barra e **Sair**. Com um aberto, o novo não abre, só mostra as configurações do
antigo. No canto de *Configurações*, ao lado da versão, aparece o código da compilação, para saber qual está rodando.

1. Feche tudo que toca música. A ilha continua no topo, com pequenos sinais: timer, lembrete, prateleira, microfone, saída de som e o clima, se houver cidade.
2. Clique nela. De cima para baixo: **Nada tocando**, timer e foco, o campo de lembrete, o próximo compromisso (ou **Nada mais hoje**) e oito blocos:
   prateleira, microfone, saída de som, fone ou controle, clima, placa de vídeo, Claude Code e Spotify. Nada fica cortado.
3. Toque uma música e abra de novo: o tocador fica no lugar de **Nada tocando**, e o resto continua embaixo.
4. No campo, escreva `testar em 2 min` e aperte Enter: a contagem aparece na linha de baixo. Escreva algo sem horário: vai para as tarefas, e um botão
   com a quantidade aparece ao lado do campo.
5. Clique em cada bloco. **Microfone** liga e desliga; **Saída de som** abre a lista; **Prateleira** abre a prateleira na própria ilha. Clima,
   Claude Code e Spotify, se ainda não foram configurados, abrem as configurações certas.
6. O bloco da placa de vídeo mostra temperatura e uso em até dois segundos, mesmo sem a ilha dela na barra. Sem placa NVIDIA, diz **Sem dados**.
7. Tocando pelo Spotify sem ter conectado a conta, o coração já aparece no tocador e leva às configurações.
8. Gire a roda para cima na ilha, sem música: fica a marquinha. Clique nela: a ilha volta.

## Foco, lembretes, próximo compromisso e chuva na ilha do topo

Comece com a ilha do topo inteira, sem a marquinha, e sem música tocando.

1. Clique na pílula de baixo e em **Foco**. A ilha aparece no topo com o tempo, pausa e **X**. A pílula não repete o tempo.
2. Toque uma música: a capa e o título aparecem, com o tempo ao lado. Pare a música: volta só o tempo.
3. Clique na ilha: abre o tocador com o timer embaixo. Encerre o foco ali: o painel continua aberto. Feche: sem música, a ilha fica só com os sinais.
4. Comece outro foco, saia do Smooth e abra de novo: o tempo continua de onde estaria.
5. No painel da pílula, aba **Tarefas**, escreva `testar lembrete em 2 min` e aperte Enter. A ilha mostra a contagem e, na hora, toca e pede
   uma resposta, mesmo com música.
6. Clique em **+10 min**: ele volta dez minutos depois. Clique no **✓**: ele não volta mais.
7. Escreva um lembrete para daqui a duas horas, por exemplo `ligar para Ana 18:00`. Ele aparece na pílula e, na última hora, passa para a ilha.
8. Gire a roda para cima na ilha, com um timer rodando: fica a marquinha, e o timer passa para a pílula. Volte com a marquinha
   ou em *Configurações → Barra*.
9. Em tela cheia nada disso aparece. Ao sair, o lembrete que venceu está esperando.
10. Em *Configurações → Clima e contas*, escolha sua cidade. O clima fica ao lado do relógio, e a ilha avisa quando é provável chover nas próximas
    três horas.
11. Em *Configurações → Notificações*, desligue **Próximo de hoje** e **Chuva a caminho**: os dois somem.

## Fase 3: clima, placa de vídeo e avisos

O Windows Sandbox não vê a placa NVIDIA: lá, a ilha dela não deve aparecer, e isso não é erro. O clima e o aviso de disco funcionam nele.

1. Em *Settings → Weather and accounts*, escolha a cidade. Em *Settings → Bar*, ligue **Weather**: surge uma ilha com a temperatura, e o clima
   sai de perto do relógio. Clique nela: abre a previsão. Arraste-a para outro lugar.
2. No seu PC, ligue **Graphics card**: a ilha mostra temperatura e uso. Compare com o Gerenciador de Tarefas, em *Desempenho → GPU*.
3. Clique na ilha: aparecem o nome da placa, o gráfico de uso, a temperatura e a memória de vídeo.
4. Em *Settings → Notifications → This computer*, ponha **Memory in use above** em 80% e **For at least** em 2 min. Só avisa se a memória passar
   disso por 2 minutos, e depois só de novo após o intervalo escolhido.
5. Abra o VALORANT com a ilha da placa ligada: o jogo deve abrir normalmente, sem reclamação do Vanguard. Nenhum aviso deve aparecer durante a
   partida; o que houver aparece depois.
6. Ponha todos em **Off**: nada mais é medido para os avisos.

## Ilha de atualização do Windows

O Sandbox não recebe atualizações, então lá só dá para ver que a ilha **não** aparece. No PC, em modo completo:

1. Em *Settings → Bar*, ligue **Windows updates**. Sem atualização pendente, nada muda na barra.
2. Com uma pendente (*Configurações → Windows Update*), espere cerca de um minuto: aparece a ilha com as setas e o ponto laranja.
3. Clique nela: mostra o tempo que o Windows calculou, se ele informou, e o que é cada atualização.
4. Clique em **Open Windows Update**: abre a tela do Windows. O Smooth não baixa nem instala nada.
5. Depois de instalar e reiniciar, a ilha some.

## Barra que acompanha a página

O Sandbox não tem o Opera; lá dá para ver só com o painel de ferramentas (F12) do Edge, encaixado à direita.

1. Em *Settings → Bar*, deixe **Keep space for the bar** desligado e **Keep to the page** ligado, com **Along the edge** em **Middle**.
2. Com o Opera maximizado, abra o WhatsApp na lateral: a barra desliza para o meio da página e não cobre o campo de texto.
3. Troque para o X, mude a largura do painel e feche-o: a barra acompanha e volta ao meio.
4. Alargue bastante o painel: as ilhas encolhem, mas nenhuma some. Aponte para uma delas para ver o texto que saiu.
5. Abra uma janela pequena por cima do Opera: a barra não se mexe. Com duas janelas lado a lado, clique numa e na outra: também não.
6. Ponha um vídeo em tela cheia e volte: tudo como antes.

Se a barra não se mexer, rode `.\smooth.exe --pages | Out-String` com o painel aberto e me mande o resultado. Ele só tem posições, sem títulos.

## Barra num canto

1. Em *Settings → Bar*, com **Keep space for the bar** desligado, escolha **Along the edge → Right side**. A barra vai para a direita, com todas as ilhas.
2. Abra o WhatsApp Web à esquerda e escreva: a barra não cobre o texto.
3. Abra a pílula, o relógio e os limites de IA: cada painel cabe na tela.
4. Escolha **Middle**: ela volta ao meio. A música não sai do lugar.

## Fase 2, parte 2: em qual monitor fica cada grupo

Precisa de dois monitores, então é no seu PC. O Sandbox serve só para o passo 1. Se o Defender acusar, pare.

1. Com um monitor só, abra com o `config.toml` que você já usava: nada muda, e *Configurações → Barra* não mostra a escolha de tela.
2. Com dois, em *Configurações → Barra*, ponha a música só na tela 2. Ela sai da 1, e a barra continua nas duas.
3. Ponha a barra na tela **Principal**. Aparece o aviso de que a outra fica sem barra. Uma janela maximizada na outra usa a tela inteira.
4. Com o mouse na tela sem barra, aperte `Win`: o Iniciar abre na tela que tem a barra. Teste também `Win+V`, `Win+A` e `Alt+Tab`.
5. Desligue a tela 2: a música vai para a principal. Ligue de novo: ela volta sozinha.
6. Troque a tela 2 de porta, se der: a música continua nela.
7. Ponha um vídeo em tela cheia só em uma: a outra não muda.
8. Arraste uma ilha com a música só na tela 2, saia e abra de novo: tudo no mesmo lugar.
9. Ponha tudo de volta em **Todas**.

## Fase 2, parte 2: organizar a barra na tela

No seu PC, primeiro com `--try`. Guarde antes uma cópia de `%LOCALAPPDATA%\Smooth\config.toml`.

1. Clique na barra com o botão direito e escolha **Organizar a barra**. Todos os grupos ganham um contorno, a música aparece mesmo parada, e um painel com
   os botões abre no meio da tela. Pelas configurações, em **Barra**, o botão **Iniciar** faz o mesmo.
2. Clique nas ilhas: nada se abre, só muda o grupo escolhido no painel.
3. Arraste a música: o grupo segue o mouse e aparecem linhas no meio, nos cantos e ao lado dos vizinhos. Perto de uma linha ela fica mais forte e puxa o grupo.
4. Arraste a barra inteira para o topo e solte: ela muda de lado, e o modo continua aberto.
5. Troque o tamanho de um grupo no painel e, com dois monitores, a tela dele.
6. Aperte **Esc**: tudo volta para onde estava. Entre de novo, mude algo e clique em **Cancelar**: também volta.
7. Entre de novo, clique em **Restaurar padrão** e depois em **Cancelar**: volta o seu arranjo. Repita e clique em **Salvar**: fica o padrão.
8. Mova algo, **não salve** e encerre o `smooth.exe` pelo Gerenciador de Tarefas. Ao abrir de novo, vale o último arranjo salvo.
9. Só com o teclado: as setas para os lados movem o grupo, para cima e para baixo trocam de borda, **Tab** passa pelos botões, **Enter** salva.
10. Fora desse modo, arrastar uma ilha rapidamente continua como antes.

## Fase 2, parte 2: arranjos

Pode ser no Sandbox ou no seu PC com `--try`.

1. Em *Configurações → Barra → Arranjos*, digite `Jogos` em **Novo arranjo** e aperte `Enter`. Nada muda na tela, e **Em uso** mostra `Jogos`.
2. Desligue algumas ilhas, arraste a música para outro canto e ponha **Esconder sozinha** em **Sempre**.
3. Em **Padrão**, clique em **Usar**: volta tudo como era. Volte para `Jogos`: as mudanças estão lá.
4. Clique com o botão direito na barra, em **Arranjos**: o que está em uso tem uma marca. Troque por ali.
5. Mude o nome em **Em uso** e clique fora. Tente dar o nome de outro arranjo: ele ganha um número.
6. Saia e abra de novo: os arranjos continuam. Exclua um: o Smooth pergunta antes, e o que está em uso não tem o botão.

## Fase 2, parte 2: tamanho e ilha de música fechada

No seu PC, primeiro com `--try`. Se puder, em telas com escalas diferentes.

1. Em *Configurações → Barra*, ponha a música em **Maior** e depois em **Pequeno**: só ela muda. Abra o tocador: ele acompanha o tamanho.
2. Com a música em **Maior**, clique em cada botão do tocador, arraste o volume e a posição: tudo responde no lugar certo.
3. Ponha a barra em **Maior**: clique nos apps, arraste um deles, abra o Iniciar, digite na busca e clique no meio do texto digitado.
4. Em modo completo, maximize uma janela: ela termina na borda da barra maior. Volte para **Geral**: a faixa diminui.
5. Arraste uma ilha da barra maior para o topo: ela continua grande. Arraste a do topo para um grupo menor: ela toma o tamanho dele.
6. Em **Ilha de música fechada**, desligue cada parte, uma por vez. Desligue todas: a capa sempre fica.
7. Ligue **Anterior, pausar e próxima**: os botões funcionam sem abrir o tocador, e o clique ao lado deles ainda abre.

## Ilha de música por cima das janelas

Guarde antes uma cópia de `%LOCALAPPDATA%\Smooth\config.toml`. Se o Defender acusar, pare. Faça primeiro no Sandbox, depois no seu PC com
`.\smooth.exe --try` e por fim em modo completo.

1. Abra com o `config.toml` que você já usava e toque uma música. A ilha aparece no topo.
2. Maximize o navegador: ele ocupa a tela até em cima, e a ilha fica por cima dele. Sem música, não sobra faixa vazia.
3. Clique ao lado da ilha, nas abas: elas respondem. Clique na ilha: abre o tocador.
4. Com o mouse na ilha, gire a roda para cima: fica só uma marquinha. Clique nela: a ilha volta.
5. Esconda também pelo botão direito, em **Deixar só uma marquinha**. Traga de volta girando a roda para baixo e puxando a marquinha.
6. Com a marquinha, saia e abra de novo: continua a marquinha. Pare a música de vez: ela fica.
7. Ponha um vídeo em tela cheia, com a ilha e depois com a marquinha: tudo sai da frente, e volta ao sair da tela cheia.
8. Em *Configurações → Barra*, desligue **Ficar por cima das janelas**: a janela maximizada termina embaixo da ilha. Ligue de novo.
9. No seu PC, abra um jogo em tela cheia: nem a ilha nem a marquinha aparecem.

## Fase 2, parte 1: música no topo e ilhas que mudam de lugar

Baixe o artefato `smooth-x64` e confira o SHA-256, como na fase 1. Antes de abrir, guarde uma cópia de
`%LOCALAPPDATA%\Smooth\config.toml`: a versão da fase 1 não entende o formato novo. Se o Defender acusar, pare.

**No Windows Sandbox**

1. Abra em modo completo. A barra deve estar embaixo, com as mesmas ilhas.
2. Toque um vídeo no Edge, com a janela **pequena e longe do topo**. A ilha de música aparece no meio do topo.
3. Clique nela: abre o tocador, com pausa e posição. `Esc` fecha.
4. Maximize o Edge: a ilha continua à vista, por cima da janela.
5. Com o Edge maximizado, feche-o pelo **X** com o mouse encostado no canto da tela. Tem de funcionar.
6. Arraste a ilha para o canto de cima, para o canto de baixo e para dentro da barra. O contorno mostra onde ela vai cair.
7. Comece a arrastar e aperte `Esc`: ela volta para onde estava.
8. Arraste a ilha do processador para fora da barra e depois de volta.
9. Em *Settings → Bar*, ponha a música em **When in the way**: com a janela maximizada ela sai, e volta com o mouse no meio da borda de
   cima. **Reset** desfaz tudo.
10. Abra *Settings*, clique em outra janela e aperte `Esc`: ela continua aberta. Só o **X** fecha.
11. Arraste *Settings* pelo título ou pelo lado esquerdo, até as bordas: ela não sai da tela. Com ela aberta, arraste uma ilha.
12. Com *Settings* aberta, troque **Size**: ela continua aberta e no lugar.
13. Saia e abra de novo: tudo no mesmo lugar. Rode o `restaurar-barra.cmd`: a barra do Windows volta.

**No seu PC**, primeiro com `.\smooth.exe --try` e depois em modo completo: repita 2 a 7 com o Spotify. O Sandbox não testa mais de um
monitor, tela cheia com a placa de vídeo, jogos nem o Defender.

# Fase 1

Baixe o artefato `smooth-x64` da execução do Actions e extraia os três arquivos na mesma pasta. Confira o arquivo no PowerShell e
compare com `SHA256SUMS.txt`:

```powershell
Get-FileHash .\smooth.exe -Algorithm SHA256
```

**Se o Defender acusar, pare.** Não crie exceção. Guarde o nome da detecção e o SHA-256 para enviar à Microsoft.

## 1. Windows Sandbox

Copie a pasta para dentro do Sandbox.

1. Dê dois cliques em `smooth.exe`. Deve aparecer a pergunta, com o caminho do `restaurar-barra.cmd`. Feche: nada deve mudar.
2. Abra de novo e escolha **modo de teste**. A barra do Windows continua no lugar.
3. Saia do Smooth, abra outra vez (a pergunta volta) e escolha **modo completo**. A barra do Windows some.
4. Saia do Smooth. A barra volta. Abra de novo: agora sem pergunta.
5. Abra o Gerenciador de Tarefas (`Ctrl+Shift+Esc`), encerre **todos** os `smooth.exe` e siga [RECUPERAR.md](RECUPERAR.md) para trazer
   a barra de volta.
6. Copie alguns textos, abra `Win+V` e fixe um. Use a lixeira no canto: ela pergunta, e **Cancelar** não apaga nada. Confirme: some tudo,
   até o fixado. Teste também em *Settings → Privacy*.
7. Em *Settings → General*, **Start with Windows** deve estar desligado. Em *Settings → About*, não deve haver busca por versão nova.
8. Em *Settings → Privacy*, troque **Forget it after**, saia, abra de novo e veja se a escolha ficou.

O Sandbox **não** testa: Bluetooth, Wi-Fi, desempenho na RTX 5060, brilho, mais de um monitor, notificações do iPhone, jogos e
VALORANT, iniciar com o Windows (ele some ao fechar) nem o comportamento do Defender no seu PC.

## 2. No seu PC, com `--try`

1. Na pasta, rode `.\smooth.exe --try`. Não deve haver pergunta, e a barra do Windows continua.
2. Veja música, volume, Wi-Fi, Bluetooth e notificações na pílula.
3. Receba um código de login. Ele aparece na pílula, mas não na lista do que foi copiado.
4. Copie uma senha do seu gerenciador. Ela não pode aparecer na lista.
5. Adicione uma agenda `.ics` e abra `%LOCALAPPDATA%\Smooth\config.toml`: o endereço deve começar com `dpapi:`. Os eventos devem
   continuar aparecendo depois de reabrir.

## 3. No seu PC, em modo completo

Só depois de tudo acima. Salve seu trabalho e deixe o `RECUPERAR.md` aberto no celular.

1. Teste barra, menu Iniciar, `Alt+Tab`, `Win+V`, um print e uma notificação.
2. Rode o `restaurar-barra.cmd` uma vez com o Smooth aberto, para saber que funciona aqui.
3. Use por um dia antes de ligar **Start with Windows**.

# Volume da música

1. Toque algo no Spotify do computador e abra a ilha de música. Embaixo deve aparecer um alto-falante, uma barra e a porcentagem.
2. Arraste a barra: só o Spotify muda. Deixe outro som tocando para comparar, e veja que o volume do Windows não se mexe.
3. Gire a roda **em cima da barra de volume**: muda o volume. Com a ilha fechada, a roda para cima ainda esconde a música.
4. Clique no alto-falante: o Spotify fica mudo. Clique de novo: volta no volume de antes.
5. Com a ilha aberta, mude o Spotify no misturador do Windows: a barra acompanha em cerca de um segundo.
6. Toque um vídeo no navegador e troque de player na ilha: a barra passa a ser a do navegador.

# Aleatório, repetir, escolher o app e cor da capa

1. Toque uma lista no Spotify e abra a ilha de música. Aleatório fica à esquerda dos botões e repetir à direita. Se não aparecerem, o app não informou ao Windows que aceita.
2. Clique em aleatório: o botão ganha cor e um ponto, e o Spotify muda junto. Mude no Spotify: a ilha acompanha.
3. Clique em repetir três vezes: tudo, esta música, desligado.
4. Toque também um vídeo no navegador. No canto do player aparece o ícone do app; clique e escolha o outro. A ilha fica nele, mesmo que o outro toque.
5. Escolha **O que estiver tocando**: a ilha volta a seguir o Windows.
6. Com o Spotify escolhido, feche o Spotify: a ilha passa para o navegador, sem sumir.
7. Clique com o botão direito na ilha de música e desmarque **Cor da capa do álbum**: ondas, barra e fundo do player passam para a cor de destaque. Marque de novo.

# Atualizador

**Depois de instalar:** rode `.\smooth.exe --install`, espere 20 segundos e procure **smooth** no Iniciar. **Smooth** e **Atualizar Smooth** devem
aparecer como apps. Abra o `atualizar-smooth.cmd` da pasta Downloads: ele deve atualizar o Smooth da pasta instalada.

A atualização de verdade só pode ser testada depois que houver uma versão publicada, mais nova que a sua. **Se o Defender acusar, pare.** Não crie
exceção; guarde o nome da detecção.

1. Abra o `atualizar-smooth.cmd` no Bloco de Notas e leia.
2. Com o Smooth aberto, abra o `atualizar-smooth.cmd`. O Smooth deve continuar funcionando durante o download, sumir por alguns segundos e voltar.
3. Se o Windows mostrar o aviso de arquivo sem assinatura, confira se o nome é `smooth.exe`.
4. Responda **S**. Abra o atualizador outra vez: ele deve dizer que você já tem a última versão.
5. Abra o `voltar-versao.cmd`: a versão anterior volta, com as configurações de antes.
6. Atualize de novo e responda **N**: ele deve voltar na hora.
7. Desligue a internet e abra o atualizador: ele avisa e nada muda.

**Saindo da 0.5.0, só uma vez:** baixe o `atualizar-smooth.cmd` da versão nova e abra esse, no lugar do atalho. Ele atualiza o Smooth instalado e os
scripts. Dali em diante, tudo é pelo botão ou pelo atalho.

**Tela de atualização.** Se o Defender acusar em qualquer passo, pare.

1. O pé do menu das configurações deve mostrar a sua versão em todas as páginas. Clique nela: abre **Updates**.
2. Clique em **Look now**. Deve aparecer a versão mais nova, ou "GitHub did not answer" se você estiver sem internet.
3. Quando houver uma versão mais nova, um ícone deve aparecer ao lado do relógio até uns 40 segundos depois de abrir. Ele leva à mesma página.
4. Clique em **Update**: abre a janela preta do atualizador. Continue como nos passos 3 e 4 acima.
5. Mude algo nas configurações, escolha a versão anterior em **Other versions** e depois volte. Cada versão deve ter as próprias configurações.
6. Desligue **Look by itself** e reabra: sem clicar em **Look now**, nada é procurado.

# Idioma

1. Abra o Smooth. Mesmo com o Windows em português, tudo deve estar em inglês.
2. Em *Settings → General*, **Language** deve ter só **English** e **Português**. Escolha **Português**: os textos mudam na hora.
3. Saia e abra de novo: continua em português, até a pergunta do início.
4. Passe pelo painel inicial, pelas configurações rápidas e por todas as páginas das configurações. Anote textos cortados ou estranhos.
5. Em **Tarefas**, escreva `dentista amanhã às 15h30`: deve entrar no dia e na hora certos.
6. No Iniciar, escreva `temporizador 10`: deve oferecer um temporizador de 10 minutos.

# Curtir no Spotify

Precisa de Premium e do seu app no painel do Spotify, com o Redirect URI `http://127.0.0.1:3000/callback`. Se o Defender ou o firewall avisar algo, pare.

1. Em *Configurações → Clima e contas → Música*, cole o **Client ID** (nunca o Client secret) e aperte Enter. Um texto errado é recusado com aviso.
2. Clique em **Conectar**: o navegador abre no Spotify. A tela deve pedir só para ver o que está tocando e para mudar a biblioteca. Aceite.
3. A página diz que pode ser fechada, e as configurações mostram **Desconectar**.
4. Toque uma música que não esteja nas curtidas e abra o player: há um coração vazio. Clique: ele enche, e a música aparece nas Músicas Curtidas.
5. Clique de novo: ela sai das curtidas. O coração sempre começa vazio, mesmo em música já curtida; clicar nela não estraga nada.
6. Toque um vídeo no navegador e escolha o navegador no player: o coração some.
7. Troque de música e clique logo em seguida: ou salva a que aparece, ou avisa que o Spotify está em outra. Nunca salva outra.
8. Saia e abra o Smooth: continua conectado. Abra `%LOCALAPPDATA%\Smooth\spotify.txt`: deve começar com `dpapi:`.
9. Desligue a internet e clique no coração: aparece um aviso, e nada trava.
10. Clique em **Desconectar**: o coração some e o `spotify.txt` também. Conecte de novo e, desta vez, cancele no navegador: volta a **Conectar**.

# Microfone, fones e saída de som

Precisa do modo completo: no modo de teste o Smooth não assume teclas, e o atalho não funciona.

1. Sem música tocando, aperte `Ctrl+Alt+M`. A ilha deve aparecer no topo com **Microfone desligado**, e um microfone vermelho fica ao lado do relógio. Aperte de novo: **Microfone ligado**.
   Repita com música: o aviso toma a ilha por dois segundos e a música volta. Com a ilha desligada, ele sai na pílula.
2. Repita durante uma chamada no Discord ou no WhatsApp, com outra pessoa confirmando que o som some e volta.
3. Desligue pelo Smooth e ligue pelas configurações de som do Windows: o sinal vermelho deve sumir sozinho.
4. Em *Configurações → Atalhos*, clique no atalho do microfone e aperte outras teclas. `Del` tira o atalho, `Esc` não muda nada.
5. Abra um jogo em janela sem borda e use o atalho. Em tela cheia exclusiva o aviso não aparece, mas o microfone deve mudar. **Se o Vanguard reclamar
   de algo, feche o Smooth e me conte.**
6. Conecte um fone ou um controle, com o Smooth aberto há mais de 10 segundos. O nome deve aparecer na ilha do topo, com a bateria se o aparelho informar. Fone com
   receptor USB próprio e controle de PlayStation normalmente não informam.
7. Clique com o botão direito na ilha da música e escolha outra saída. O som deve mudar na hora.
8. O Bluetooth só dá para testar depois de resolver o erro do driver dele.

# Prateleira de arquivos

Use cópias de arquivos sem importância. Se o Defender acusar, pare.

1. Sem música tocando, comece a arrastar um arquivo do Explorer. A ilha aparece no topo. Leve o arquivo até ela: a prateleira abre. Solte.
2. O arquivo original continua na pasta de onde saiu. A ilha fica no topo com o número de arquivos.
3. Clique na ilha e arraste o arquivo para outra pasta, para um chat e para o navegador. Ele é copiado, e continua na prateleira.
4. Solte três arquivos de uma vez e use **Arrastar todos**: os três vão juntos. Um clique nesse botão copia todos, para colar com `Ctrl+V`.
5. Apague ou mude de pasta um dos originais e abra a prateleira: ele aparece como **Não está mais lá**, e **Arrastar todos** leva só os outros.
6. Tire um pelo **X** e depois esvazie pela lixeira. Os arquivos originais continuam no lugar.
7. Deixe um arquivo na prateleira, saia do Smooth e abra de novo: ele continua lá.
8. Com música tocando, solte um arquivo na ilha da música: ele vai para a prateleira, e a música continua.
9. Arraste um arquivo e aperte `Esc`: a ilha volta ao que era. Com um vídeo em tela cheia, ela não aparece.
