# O Claude vê o estado do PC

Um servidor MCP local, só de leitura, que o Claude Code e o Claude Desktop abrem quando precisam. Vem desligado.

## Ligar

1. Instale o Node.js 26 LTS pelo instalador de nodejs.org.
2. Em *Settings → Weather and accounts → Claude*, ligue **Let Claude look at this computer**. Espere um ou dois minutos pela primeira medição.
3. **Claude Code:** clique em **Copy**, cole no Prompt de Comando (não no PowerShell) e aperte Enter.
4. **Claude Desktop:** clique em **Copy**. No Claude Desktop, abra *Configurações → Desenvolvedor → Editar configuração* e cole no arquivo. Se já houver
   algo em `mcpServers`, acrescente só a parte `"smooth"`. Feche e abra o Claude Desktop.

Se mudar o Smooth ou o Node de pasta, copie de novo.

## O que ele pode perguntar

| Ferramenta | Responde |
|---|---|
| `computer_status` | processador, memória, placa de vídeo, discos e rede no último minuto |
| `computer_history` | médias e picos de até 24 horas |
| `top_processes` | programas que mais usam processador ou memória |
| `recent_alerts` | o que as regras do Smooth acharam em 24 horas |
| `startup_programs` | programas que iniciam com o Windows, e se estão ligados |

Exemplos:

- "O Smooth avisou que a placa de vídeo está quente. O que estava rodando e desde quando?"
- "Faça uma revisão do meu PC: algo fora do normal nas últimas 24 horas?"
- "Quais programas que iniciam com o Windows eu poderia desligar?"

Quem vigia o tempo todo são as regras do Smooth, sem IA. O Claude só olha quando você pergunta.

## O que ele não vê e não faz

- Não vê o que você copiou, notificações, conteúdo de arquivos, pastas, linhas de comando, senhas ou títulos de janelas.
- Não muda, não encerra e não apaga nada. Não existe ferramenta para isso.
- O servidor não tem rede e só lê a própria pasta e `%LOCALAPPDATA%\Smooth\claude`. O Node.js impede o resto.
- Nomes de programas vão marcados como dados, sem quebras de linha e com no máximo 80 caracteres. Um programa pode ter um nome feito para enganar a IA:
  se o Claude sugerir algo estranho por causa de um nome, desconfie.

**Vai para a internet:** o que o Claude consultar entra na conversa, e ela vai para a Anthropic. Isso inclui os nomes dos programas abertos.

Desligar a opção apaga os arquivos. Para tirar o servidor do Claude Code, use `claude mcp remove smooth`.
