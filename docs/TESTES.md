# Roteiro de teste da fase 1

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

# Idioma

1. Abra o Smooth. Mesmo com o Windows em português, tudo deve estar em inglês.
2. Em *Settings → General*, **Language** deve ter só **English** e **Português**. Escolha **Português**: os textos mudam na hora.
3. Saia e abra de novo: continua em português, até a pergunta do início.
4. Passe pelo painel inicial, pelas configurações rápidas e por todas as páginas das configurações. Anote textos cortados ou estranhos.
5. Em **Tarefas**, escreva `dentista amanhã às 15h30`: deve entrar no dia e na hora certos.
6. No Iniciar, escreva `temporizador 10`: deve oferecer um temporizador de 10 minutos.
