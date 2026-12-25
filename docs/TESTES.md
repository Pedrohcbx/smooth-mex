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

# Atualizador

A atualização de verdade só pode ser testada depois que houver uma versão publicada, mais nova que a sua. **Se o Defender acusar, pare.** Não crie
exceção; guarde o nome da detecção.

1. Abra o `atualizar-smooth.cmd` no Bloco de Notas e leia.
2. Com o Smooth aberto, abra o `atualizar-smooth.cmd`. O Smooth deve continuar funcionando durante o download, sumir por alguns segundos e voltar.
3. Se o Windows mostrar o aviso de arquivo sem assinatura, confira se o nome é `smooth.exe`.
4. Responda **S**. Abra o atualizador outra vez: ele deve dizer que você já tem a última versão.
5. Abra o `voltar-versao.cmd`: a versão anterior volta, com as configurações de antes.
6. Atualize de novo e responda **N**: ele deve voltar na hora.
7. Desligue a internet e abra o atualizador: ele avisa e nada muda.
