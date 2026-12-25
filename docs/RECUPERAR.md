# Recuperar a barra de tarefas

Use quando a barra do Windows sumiu e o Smooth não a devolveu, por exemplo porque o Defender removeu o `smooth.exe`.

## Com o `restaurar-barra.cmd`

Deixe o arquivo na mesma pasta do `smooth.exe`. Ele não usa o `smooth.exe`, então funciona mesmo que o programa tenha sido
apagado. Não precisa de administrador.

1. Aperte <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> para abrir o Gerenciador de Tarefas. Ele abre mesmo sem a barra.
2. Escolha **Executar nova tarefa**.
3. Clique em **Procurar** e abra o `restaurar-barra.cmd`. Não marque a opção de administrador.

Ele encerra o Smooth, junto com o processo que o vigia, e reinicia o Explorer. As janelas de pastas abertas se fecham; os outros
programas continuam. Se o Windows mostrar um aviso, é porque o arquivo veio da internet e não tem assinatura. Ele é texto: dá para
abrir no Bloco de Notas e ler antes.

## Sem o arquivo

No mesmo **Executar nova tarefa**, digite `cmd /c taskkill /F /IM smooth.exe & taskkill /F /IM explorer.exe & start explorer.exe`.

## A barra só aparece quando o mouse encosta na borda

Para tirar a barra do caminho, o Smooth liga a opção do Windows que a oculta sozinha. Depois de uma queda, ela pode continuar ligada:

1. Abra **Configurações** (<kbd>Win</kbd>+<kbd>I</kbd>).
2. Vá em **Personalização**, **Barra de tarefas**, **Comportamentos da barra de tarefas**.
3. Desmarque **Ocultar automaticamente a barra de tarefas**.
