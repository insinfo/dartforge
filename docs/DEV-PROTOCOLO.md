# `dfdev/1` — o compilador residente a pedido

Contrato entre o compilador residente (`dartforge dev --protocol`,
`crates/dev/src/protocol.rs`) e o processo que o dirige: um servidor de
desenvolvimento que já vigia os arquivos, sabe quando um lote de mudanças
terminou (um gerador escreveu tudo o que tinha a escrever) e decide o que mostrar
no navegador. Sem `--protocol`, `dartforge dev` e `dartforge serve` continuam
vigiando os arquivos por conta própria, a cada `--interval`.

```text
dartforge dev <entrada.dart> -o <saída> --protocol
    [--packages <package_config.json>] [--sdk <lib>]
    [-Dnome=valor] [--language-version x.y] [--enable-experiment=a,b]
```

## 1. Transporte

* stdin/stdout do processo filho, **um objeto JSON por linha**, em UTF-8. A
  stdout é só do protocolo; a stderr é log livre (avisos de tipo do motor de
  build, por exemplo) e não deve ser interpretada.
* As convenções são as do `dfexec/1` ([`BUILD-PROTOCOLO.md`](BUILD-PROTOCOLO.md)):
  `"t"` é o tipo da mensagem e `"id"` o inteiro não negativo que quem pede
  escolheu; a resposta traz o mesmo.
* Um pedido de cada vez: os pedidos são atendidos na ordem de chegada. Quem
  manda outro antes da resposta espera na fila; não há cancelamento.
* O leitor deve ignorar os campos que não conhece: campos novos não mudam a
  versão.

## 2. Começo e fim

```json
← {"t":"hello","protocol":"dfdev/1","compiler":"<versão>","input":"web/main.dart","output":"build/dev","features":[]}
→ {"t":"end"}
← {"t":"end"}
```

O `hello` sai quando o SDK foi aberto; nada é compilado antes do primeiro
`compile`. Uma linha de comando ou um SDK inválido encerra o processo com código
1 e o motivo na stderr, sem `hello`. Fechar a stdin também encerra.

`features` lista o que o processo tem além do básico. Hoje há um só,
`"warnings"` (seção "Avisos"), que o gerador do ngx (`dartforge ngx --protocol`)
tem e o `dartforge dev --protocol` não. Um `hello` sem `features` (de uma versão
anterior) vale como `[]`.

## 3. `compile`

```json
→ {"t":"compile","id":1}
→ {"t":"compile","id":2,"changed":["/app/lib/a.dart"],"removed":["/app/lib/b.dart"]}
```

* `changed`: caminhos dos arquivos criados ou alterados desde o último pedido;
  `removed`: os apagados. As duas listas têm o mesmo efeito (o arquivo é lido de
  novo, se ainda fizer parte do programa); a separação é só para quem pede.
* Com qualquer das duas listas, a sessão **não consulta o disco** em busca de
  outras mudanças: o que não foi citado é dado como igual. Sem nenhuma, ela mesma
  procura o que mudou (um `stat` por arquivo, o que a vigilância faz).
* Caminhos de arquivos que o programa não usa são aceitos e não custam nada.
  Mudança no `package_config.json` ou nas opções pede um processo novo.
* O que um pedido recusado citou não precisa ser citado de novo.

```json
← {"t":"compiled","id":2,"success":true,"diagnostics":[],
   "changed":["packages/app/a.js"],"removed":["packages/app/b.js"],
   "entry":"main.mjs","ms":41.3}
```

* `success`: a revisão compilou e está no diretório de saída.
* `changed`: os módulos cujo texto mudou, relativos ao diretório de saída, já
  gravados; todos eles na primeira compilação. `removed`: os de bibliotecas que
  saíram do programa, ou que um ciclo de imports juntou a outro módulo, já
  apagados. As duas listas vazias com `success: true`
  dizem que não há nada a recarregar (um comentário mudou).
* `entry`: o módulo que o HTML carrega; `ms`: o tempo do pedido.

### Recusa

Qualquer erro de compilação recusa a revisão, como no `dart2js` e no DDC:
`success` é `false`, `changed` e `removed` vêm vazias e o diretório de saída
**fica com a última revisão que compilou**. `diagnostics` tem todos os erros
das bibliotecas afetadas, na ordem dos arquivos do programa:

```json
{"severity":"error","file":"/app/lib/a.dart","line":3,"column":15,
 "code":"invalid_assignment",
 "message":"A value of type 'String' can't be assigned to a variable of type 'int'.",
 "rendered":"/app/lib/a.dart:3:15: Error: A value of type …\n  int value = 'text';\n              ^"}
```

* `file` é absoluto; `line` e `column` começam em 1, a coluna em unidades UTF-16,
  como no CFE. Os três são `null` quando o erro não é de um arquivo (o SDK, a
  escrita da saída).
* `rendered` é o texto do CFE (`caminho:linha:coluna: Error: mensagem`, a linha
  do fonte e o cursor), pronto para o terminal ou para quem já lê a saída do
  `frontend_server`.
* `code` é o nome do erro no analyzer, ou `null`. O texto da `message` é o do
  analyzer e pode ser outro que o do CFE para o mesmo erro; a posição é o começo
  do trecho que o analyzer marca, que numa chamada ou num acesso a membro pode
  ficar antes da coluna do CFE.
* Em `diagnostics`, `severity` é sempre `"error"`: um aviso nunca recusa e só vai
  para `warnings` (seção seguinte), a quem pedir.

Um erro de sintaxe ou um import que não existe impede de analisar os tipos: nesse
caso vêm só os erros de carga.

### Avisos

Só com `"warnings"` em `features` no `hello`. O cliente pede os avisos em cada
`compile`, e só então a resposta traz o campo:

```json
→ {"t":"compile","id":3,"changed":["/app/lib/a.dart"],"warnings":true}
← {"t":"compiled","id":3,"success":true,"diagnostics":[],"changed":["lib/a.ngx.dart"],
   "removed":[],"entry":null,"refused":[],"ms":4.2,
   "warnings":[{"severity":"warning","file":"/app/lib/a.dart","line":7,"column":3,
     "code":"NG8113","message":"B is not used within the template of A",
     "rendered":"/app/lib/a.dart:7:3: warning NG8113: B is not used within the template of A\n  imports: [B],\n  ^",
     "library":"/app/lib/a.dart"}]}
```

* `warnings` é a lista **inteira** dos avisos do programa naquele estado, e não só
  os das bibliotecas refeitas: o cliente troca a sua lista pela nova, sem guardar
  estado. Vem também com `success: false`, e então é a da última revisão que deu
  certo (uma recusa não muda os avisos).
* A ordem é a dos fontes; dentro de um fonte, a do gerador.
* Cada aviso tem os campos de um item de `diagnostics`, com `severity`
  `"warning"`, mais `library`: o fonte `.dart` a que ele pertence (o aviso de uma
  folha de estilo ou de um template externo pertence à biblioteca do componente;
  `file` é a folha ou o template). `code` é `null` quando o aviso não tem código;
  `rendered` começa então com `caminho:linha:coluna: warning: mensagem`.
* Os avisos da configuração dos navegadores, que não são de uma biblioteca,
  continuam só na stderr.

Compatibilidade nos dois sentidos, sem mudar a versão:

* Cliente antigo, processo novo: o cliente não manda `"warnings": true` e a
  resposta não tem o campo; `features` no `hello` é ignorado, como todo campo
  desconhecido.
* Cliente novo, processo antigo ou `dartforge dev --protocol`: `features` falta ou
  não tem `"warnings"`, e o cliente não deve contar com o campo. Se pedir mesmo
  assim, o pedido é aceito e a resposta vem sem `warnings`.

### Pedido inválido

```json
← {"t":"error","id":7,"message":"\"changed\" must be a list of paths"}
```

`id` é `null` quando não deu para ler o do pedido. A conversa continua.
