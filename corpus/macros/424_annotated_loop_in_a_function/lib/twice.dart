import 'package:macros/macros.dart';

macro class Twice implements FunctionDeclarationsMacro {
  const Twice();

  @override
  Future<void> buildDeclarationsForFunction(
      FunctionDeclaration function, DeclarationBuilder builder) async {
    final name = function.identifier.name;
    final parameter = function.positionalParameters.single;
    builder.declareInLibrary(DeclarationCode.fromParts([
      function.returnType.code,
      ' ${name}Twice(',
      parameter.type.code,
      ' ${parameter.identifier.name}) => ',
      function.identifier,
      '(${parameter.identifier.name}) + ',
      function.identifier,
      '(${parameter.identifier.name});',
    ]));
  }
}
