# Companheiro em Node.js: desenho e protocolo

Desenho da fase 4. O canal, a integração de teste, o iPhone (`docs/IPHONE.md`)
e o servidor para o Claude (`docs/CLAUDE-MCP.md`) existem.

O companheiro é um processo separado, em TypeScript, para o que precisa de internet, login ou rede: Spotify, iPhone, MCP. O Smooth continua
pequeno e funciona inteiro sem ele.

## Como distribuir

| | Node instalado (recomendado) | Executável único (SEA) |
| --- | --- | --- |
| O que roda | `node.exe` oficial, assinado pela OpenJS, com os arquivos `.ts` da pasta `companion/` | uma cópia do `node.exe` com o nosso código dentro |
| Defender | o programa é conhecido e assinado; o nosso código é texto legível | colocar código dentro desfaz a assinatura: vira um `.exe` grande e desconhecido, o tipo de arquivo que mais gera alarme falso |
| Tamanho | alguns KB no Smooth; o Node ocupa cerca de 90 MB, uma vez | cerca de 90 MB a cada versão |
| Correções de segurança | atualize o Node | é preciso gerar outra versão do Smooth |
| Você altera | edite o `.ts` e reabra | recompile |
| Custo | instalar o Node uma vez | nenhum |

**Recomendação: Node instalado, versão 26 LTS ou mais nova.** Ela executa TypeScript sem compilar, então não há pasta `dist` nem etapa de build. No
Node, o SEA ainda está em desenvolvimento.

O Smooth procura o `node.exe` só dentro de *Arquivos de Programas*, na pasta que o instalador oficial registra. Não usa o `PATH`, onde outro
programa poderia colocar um `node.exe` falso. Um Node instalado pelo nvm em outra pasta não é achado. Sem Node, as integrações mostram "precisa do Node.js" e um link.

## Abrir e fechar

- Só existe se alguma integração estiver ligada. Todas começam desligadas.
- Desligar a última, ou fechar o Smooth, encerra o companheiro. Ele fica num *job object*, então morre junto mesmo se o Smooth travar.
- Se cair, o Smooth mostra "desconectado" e tenta de novo após 1, 5 e 30 segundos. Na quarta queda em dez minutos, para e espera um clique.
- Parado, usa por volta de 45 MB de memória e nenhum processador. É o preço de um processo Node.

Ele roda com o modelo de permissões do Node: lê só a própria pasta, não escreve em disco (com o iPhone ligado, só na pasta dos arquivos dele), não abre programas e não carrega módulos nativos. A rede fica
liberada, porque o pipe também conta como rede para o Node. É um cinto de segurança contra erro nosso; não protege de código malicioso.

## O pipe

1. O Smooth cria `\\.\pipe\smooth-<128 bits aleatórios>`, novo a cada início, com uma única instância e recusando conexões de outros computadores.
2. A permissão do pipe é só do seu usuário do Windows.
3. O nome, uma chave de uso único e a pasta em que ele pode escrever vão ao companheiro pela entrada padrão. Na linha de comando, outros programas poderiam ler.
4. Quando alguém conecta, o Smooth confere se o número do processo é o do Node que ele abriu, e se a chave está certa. Senão, desconecta.

Isso impede outros usuários e enganos. Um programa malicioso já rodando no seu usuário continua sendo capaz de muita coisa, com ou sem o pipe.

## As mensagens

Uma por linha, em JSON UTF-8, com no máximo 64 KB. Cada lado valida tudo: tipo desconhecido, campo que falta, sobra ou passa do tamanho fazem a
mensagem ser descartada. Linha grande demais, JSON inválido ou mais de 100 mensagens por segundo encerram a conexão.

```json
{"v":1,"id":7,"type":"action","name":"spotify","action":"like","args":{}}
```

`v` é a versão do protocolo. `id` aparece quando há resposta, e a resposta traz o mesmo número. Sem resposta em 10 segundos, conta como erro.

| Do Smooth | Para quê |
| --- | --- |
| `welcome` | aceita o companheiro e diz quais integrações estão ligadas |
| `enable`, `disable` | liga ou desliga uma integração |
| `action` | pede algo de uma lista fechada, por integração |
| `secret` | responde a um pedido de segredo |
| `ping` | confere se está vivo, só depois de um pedido sem resposta; sem `pong` em 10 segundos, conta como queda |
| `bye` | pede para encerrar; após 2 segundos o Smooth encerra |

| Do companheiro | Para quê |
| --- | --- |
| `hello` | versão do protocolo e a chave de uso único |
| `state` | estado de uma integração: `off`, `connecting`, `ready`, `needs-login`, `error`, com um código curto |
| `data` | o que a integração mostra, com formato definido por ela |
| `result` | deu certo ou não, para uma `action` |
| `secret-get`, `secret-set`, `secret-delete` | segredos da própria integração |
| `pong` | está vivo |

Não existe mensagem para executar comando, abrir arquivo ou abrir endereço qualquer. O texto vindo da internet é mostrado como texto, nunca
interpretado. Versões diferentes do protocolo não conversam: o Smooth mostra "atualize o companheiro".

## Segredos e registro

- Só o Smooth guarda segredos, protegidos com DPAPI como já faz com os calendários, num arquivo à parte do `config.toml`. O companheiro pede quando precisa e
  mantém só na memória. Uma integração não lê o segredo de outra.
- O registro local tem horário, integração e código do erro. Nunca conteúdo, token, título de música ou endereço completo.

## Pastas

```text
companion/
  package.json        versão mínima do Node; nenhuma dependência em uso
  package-lock.json   só ferramentas de desenvolvimento (typescript, @types/node), com versão fixa
  src/main.ts         conecta, valida e distribui
  src/protocol.ts     as mensagens e a validação
  src/integrations/   uma pasta por integração
  test/               node:test, com exemplos também usados pelos testes do Rust
```

Os exemplos de mensagens válidas e inválidas ficam num arquivo só, lido pelos testes dos dois lados: se um mudar o formato, o Actions acusa.

## A integração de teste

Só responde a hora, sem usar internet. Serve para ver o companheiro ligar, desligar, cair e voltar antes de haver qualquer login. Fica em
*Settings → Weather and accounts → Companion*.

## Uma integração nova

1. Crie `companion/src/integrations/<nome>.ts`, com `start` e `act`, e registre em `src/main.ts`.
2. No Smooth: um interruptor em `Companion` (`crates/core/src/config.rs`), e o que mostrar em `App::companion`.
3. Rode `npm ci`, `npm run check` e `npm test` na pasta `companion`.

## Atualizar

O `atualizar-smooth.cmd` traz também o `companion.zip` da versão e confere o SHA-256. A pasta de antes fica como `companion.anterior`, e o
`voltar-versao.cmd` a devolve. O que você tiver mudado nos arquivos `.ts` instalados fica só nessa pasta, e some na atualização seguinte.
