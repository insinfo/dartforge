| UP210 | Compilador comum (CFE) | parada do compilador | um membro externo de uma extensão genérica com `@Native` para o compilador ao gravar o programa (`StructuralParameter … is not indexed`) | continua no 3.14.5 | não buscado |
| UP211 | Compilador comum (CFE) | parada do compilador | uma variável externa com `@Native<Pointer<Void>?>` para o compilador (`Invalid type InterfaceType(Pointer<Void>?)`) | só no 3.14.5; o 3.6.2 compila | não buscado |
| UP250 | Compilador comum (CFE) | programa válido recusado | dentro de uma extensão, o nome simples de uma variável `external` dela não é achado | corrigido no 3.14.5 | não buscado |

### UP210

**CFE: an `external` member of a generic extension with `@Native` stops the compiler**

```dart
import 'dart:ffi';
extension X<T extends Object> on T {
  @Native<Int32 Function(Handle)>(symbol: 'abs')
  external int f();
}
void main() {}
```

- **Expected:** the program compiles, as with an extension that is not generic.
- **Actual:** `Invalid argument(s): Type parameter StructuralParameter(T) is not indexed`, in `BinaryPrinter.visitStructuralParameterType` (`pkg/kernel/lib/binary/ast_to_binary.dart`), in 3.6.2 and in 3.14.5.
- *Origem:* matriz de `dart:ffi` da N404 e da N423, 02/01/2027.

### UP211

**CFE: an `external` variable with a nullable pointer as its native type stops the compiler**

```dart
import 'dart:ffi';
@Native<Pointer<Void>?>(symbol: 'environ')
external Pointer<Void>? a;
void main() {}
```

- **Expected:** an error at the annotation, or the program as in 3.6.2, which compiles it.
- **Actual:** in 3.14.5, `Crash when compiling: Invalid type InterfaceType(Pointer<Void>?)`, in `InvalidNativeTypeCfe.generateLoad` (`pkg/vm/lib/modular/transformations/ffi/native_type_cfe.dart`).
- *Origem:* matriz de `dart:ffi` da N404 e da N423, 02/01/2027.

### UP250

**CFE: an `external` variable of an extension is not found by its simple name**

```dart
extension X on String {
  external int a;
  int get own => a;
}
void main() {
  try { ''.own; } catch (e) { print(e.runtimeType); }
}
```

- **Expected:** `NoSuchMethodError`, from the getter without an implementation, as in 3.14.5; `this.a` in the same place gives it in 3.6.2 too.
- **Actual:** 3.6.2 refuses the program: `Undefined name 'a'`, and `Setter not found` for an assignment.
- *Origem:* matriz de `dart:ffi` da N404 e da N423, 02/01/2027.

