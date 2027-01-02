O diff nunca foi compilado. O que rodou foi o texto novo do runtime com um compilador publicado (`sim.py`), sempre antes da JS158:
- 880 programas, `main` 87d165707 -O1, perfil novo e sem cache: 0 diferenças no Chrome 103 (macOS 10.11) e 0 no Chrome 153 (Windows).
- Node, bc56af415, `native_classes`, `_fonts`, `native_object_text` e `_late`, -O1 a -O4, com e sem SSA: 32 de 32 iguais ao dart2js, e nenhum construtor lido na carga.
- As correções de texto acham o seu lugar nos dois SDKs como antes (`allpatch.py`, árvore antes e depois sobre 7c3c1d223: a mesma lista).

**Não rodado**, e a entrega dependia disto: a mesma conferência sobre um `main` com a JS158 (`all7.sh`: as 880 em -O1 e -O4, os quatro programas com objetos de outra janela, `window` como primeiro objeto, a primeira forma de uso de cada classe, e os testes html/js do SDK). A mudança das duas linhas do emissor (`with_native_class`) não foi rodada de forma nenhuma.