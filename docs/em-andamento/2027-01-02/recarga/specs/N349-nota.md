Nota da accc sobre a N349 (#449), para a N200 refeita por cima da N147.
Diff target/tmp-sdk314/out/n349.diff bc84fe6d4386, arvore de8cd1ecfcc0, sobre a N147 c5688c95b456. Nomes fixos; o resto do diff vai a debate.
1. CallRuntime dartforge_list_takes args [(lista, Ref), (Constant::String(receita), Type::Ref)] ret I64; depois ICmp(Eq, r, Int(-1)). "D" = dynamic ou com variaveis. Comparar pelo texto. So emit_list_takes sabe emitir a constante. 0 0 0. So depois da conferencia de classe (length != 0). -1 = gravacao direta.
2. dartforge_rti_e e dartforge_list_takes entram em KEEPS_LISTS (0 0 0).
3. Seletores do caminho lento, com c: ou tc: -> + - * / ~/ % < <= > >= & | ^ << >> >>> unary- ~ ; gravacao c:[]= tc:[]=.
4. Bloco lento dos operadores: sem phi, entra-se so pelo lado falso de um teste; pode ter uma caixa antes do seletor. No * com SDK certificado comeca com testes de classe e o seletor fica num bloco mais para dentro (primitive_multiply.rs). O da gravacao tem dois antecessores.
