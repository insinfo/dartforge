// The Kernel of the CFE in the text form of `src/dump.rs`.
//
//   dart compile js --stage=cfe -o x.dill main.dart        (the same SDK version
//   dart --packages=… dump.dart x.dill URI_PREFIX…    as pkg/kernel)
//
// One line per member with a body: `library URI <tab> Class.member <tab> text`.
import 'dart:io';
import 'package:kernel/kernel.dart';
import 'package:kernel/binary/ast_from_binary.dart';

void main(List<String> args) {
  final component = Component();
  BinaryBuilder(File(args[0]).readAsBytesSync()).readComponent(component);
  for (final l in component.libraries) {
    final uri = '${l.importUri}';
    if (!args.skip(1).any(uri.startsWith)) continue;
    void member(String prefix, Procedure p) {
      if (p.isSynthetic || p.isAbstract || p.function.body == null) return;
      if (Dumper().function(p.function).contains(' _#')) return;
      stdout.writeln('$uri\t$prefix${plain(p.name.text)}'
          '${p.isSetter || p.name.text.contains('set#') ? '=' : ''}'
          '\t${Dumper().function(p.function)}');
    }
    void field(String prefix, Field f) {
      // The target of dart2js lowers the late ones.
      if (f.name.text.contains('#')) return;
      final e = f.initializer;
      // The front end gives a `null` to the ones without an initializer.
      stdout.writeln('$uri\tfield $prefix${f.name.text}\t'
          '${e == null || e is NullLiteral || e is ConstantExpression && e.constant is NullConstant ? 'none' : Dumper().expr(e)}');
    }
    for (final p in l.procedures) member('', p);
    for (final f in l.fields) field('', f);
    for (final c in l.classes) {
      if (c.isAnonymousMixin) continue;
      for (final f in c.fields) field('${c.name}.', f);
      for (final k in c.constructors) {
        final name = k.name.text.isEmpty ? 'new' : k.name.text;
        stdout.writeln('$uri\tnew ${c.name}.$name\t'
            '${Dumper().function(k.function, k.initializers)}');
      }
      for (final p in c.procedures) member('${c.name}.', p);
    }
  }
}

/// `Ext|get#x` is `x`.
String plain(String name) {
  final x = name.lastIndexOf('|');
  if (x >= 0 && x + 1 < name.length && name != '|') name = name.substring(x + 1);
  for (final p in const ['get#', 'set#']) {
    if (name.startsWith(p)) name = name.substring(p.length);
  }
  return name;
}

class Reads extends RecursiveVisitor {
  final Variable variable;
  bool found = false;
  Reads(this.variable);
  @override
  void visitVariableGet(VariableGet node) {
    if (node.variable == variable) found = true;
  }
}

class Dumper {
  final Set<Object> constants = {};
  final List<LabeledStatement> labels = [];
  final Set<LabeledStatement> used = {};
  final List<SwitchStatement> switches = [];

  String initializer(Initializer i) => switch (i) {
        // A field that this constructor leaves without a value.
        FieldInitializer(:final value) when i.isSynthetic && value is NullLiteral => '',
        FieldInitializer() => '${i.field.name.text} = ${expr(i.value)}; ',
        SuperInitializer() => 'super ${constructor(i.target)}${args(i.arguments)}; ',
        RedirectingInitializer() => 'this ${constructor(i.target)}${args(i.arguments)}; ',
        LocalInitializer() => 'let # ${expr(i.variable.initializer!)}; ',
        AssertInitializer() => '${stmt(i.statement)} ',
        _ => '?${i.runtimeType} ',
      };

  String constructor(Constructor k) => k.name.text.isEmpty ? 'new' : k.name.text;

  String function(FunctionNode f, [List<Initializer> initializers = const []]) {
    final names = [
      for (final p in f.positionalParameters) name(p),
      for (final p in f.namedParameters) name(p),
    ];
    final outer = labels.toList();
    labels.clear();
    final body = initializers.map(initializer).join() + (f.body == null ? 'none' : stmt(f.body!));
    labels
      ..clear()
      ..addAll(outer);
    return '(fn (${names.join(' ')}) $body)';
  }

  // A name that the CFE made is not in the source.
  String name(Variable v) {
    final n = v.cosmeticName;
    return n == null || n == '_' || n.contains('#') || v.isSynthesized || v.isWildcard ? '#' : n;
  }

  String args(Arguments a) => [
        for (final x in a.positional) ' ${expr(x)}',
        for (final x in a.named) ' ${x.name}:${expr(x.value)}',
      ].join();

  String exprs(Iterable<Expression> l) => l.map((x) => ' ${expr(x)}').join();
  String opt(Expression? e) => e == null ? 'none' : expr(e);

  bool isConstant(Expression e) =>
      e is BasicLiteral || e is ConstantExpression || e is StaticTearOff || e is TypeLiteral ||
      e is ConstructorTearOff || e is RedirectingFactoryTearOff ||
      e is VariableGet && constants.contains(e.variable);

  String expr(Expression e) {
    if (isConstant(e)) return 'K';
    switch (e) {
      case ThisExpression():
        return 'this';
      case VariableGet():
        return name(e.variable);
      case VariableSet():
        return '(set ${name(e.variable)} ${expr(e.value)})';
      case DynamicGet():
        return '(dget ${e.name.text} ${expr(e.receiver)})';
      case InstanceGet():
        return '(get ${e.name.text} ${expr(e.receiver)})';
      case InstanceTearOff():
        return '(tear ${e.name.text} ${expr(e.receiver)})';
      case FunctionTearOff():
        return '(tear call ${expr(e.receiver)})';
      case DynamicSet():
        return '(dset ${e.name.text} ${expr(e.receiver)} ${expr(e.value)})';
      case InstanceSet():
        return '(put ${e.name.text} ${expr(e.receiver)} ${expr(e.value)})';
      case SuperPropertyGet():
        final t = e.interfaceTarget;
        return '(super.${t is Procedure && t.kind == ProcedureKind.Method ? 'tear' : 'get'} ${e.name.text})';
      case SuperPropertySet():
        return '(super.put ${e.name.text} ${expr(e.value)})';
      case StaticGet():
        return '(sget ${plain(e.target.name.text)})';
      case StaticSet():
        return '(sput ${plain(e.target.name.text)} ${expr(e.value)})';
      case RecordIndexGet():
        return '(rget \$${e.index + 1} ${expr(e.receiver)})';
      case RecordNameGet():
        return '(rget ${e.name} ${expr(e.receiver)})';
      case DynamicInvocation():
        return '(dcall ${e.name.text} ${expr(e.receiver)}${args(e.arguments)})';
      case InstanceInvocation():
        return '(call ${e.name.text} ${expr(e.receiver)}${args(e.arguments)})';
      case InstanceGetterInvocation():
        // The arguments run before the read; the CFE moved them out already.
        final t = e.interfaceTarget.getterType;
        final how = t is DynamicType
            ? 'dcall call'
            : t is InterfaceType && '${t.classNode.name}' != 'Function'
                ? 'call call'
                : 'fcall';
        return '($how (get ${e.name.text} ${expr(e.receiver)})${args(e.arguments)})';
      case FunctionInvocation():
        return '(fcall ${expr(e.receiver)}${args(e.arguments)})';
      case LocalFunctionInvocation():
        return '(local ${name(e.variable)}${args(e.arguments)})';
      case EqualsNull():
        return '(null? ${expr(e.expression)})';
      case EqualsCall():
        return '(== ${expr(e.left)} ${expr(e.right)})';
      case SuperMethodInvocation():
        return '(super.call ${e.name.text}${args(e.arguments)})';
      case StaticInvocation():
        final n = e.target.name.text;
        return '(static ${n.isEmpty ? 'new' : plain(n)}${args(e.arguments)})';
      case ConstructorInvocation():
        final n = e.target.name.text;
        return '(new ${n.isEmpty ? 'new' : n}${args(e.arguments)})';
      case Instantiation():
        final f = expr(e.expression);
        return f == 'K' ? f : '(inst $f)';
      case Not():
        return '(not ${expr(e.operand)})';
      case LogicalExpression():
        return '(${e.operatorEnum == LogicalExpressionOperator.AND ? 'and' : 'or'} ${expr(e.left)} ${expr(e.right)})';
      case ConditionalExpression():
        return '(if ${expr(e.condition)} ${expr(e.then)} ${expr(e.otherwise)})';
      case StringConcatenation():
        final parts = <String>[];
        for (final x in e.expressions.map(expr)) {
          if (x != 'K' || parts.isEmpty || parts.last != x) parts.add(x);
        }
        return '(str ${parts.join(' ')})';
      case IsExpression():
        return '(is ${expr(e.operand)})';
      case AsExpression():
        final x = expr(e.operand);
        if (e.isUnchecked) return x;
        return e.isCovarianceCheck
            ? '(covariant $x)'
            : e.isForDynamic
                ? '(dynamic $x)'
                : e.isTypeError
                    ? '(implicit $x)'
                    : '(as $x)';
      case NullCheck():
        return '(! ${expr(e.operand)})';
      case Throw():
        return '(throw ${expr(e.expression)})';
      case Rethrow():
        return 'rethrow';
      case AwaitExpression():
        return '(await ${expr(e.operand)})';
      case ListLiteral():
        return '(list${exprs(e.expressions)})';
      case SetLiteral():
        return '(set-of${exprs(e.expressions)})';
      case MapLiteral():
        return '(map${[for (final x in e.entries) ' ${expr(x.key)} ${expr(x.value)}'].join()})';
      case RecordLiteral():
        return '(record${exprs(e.positional)}${[for (final x in e.named) ' ${x.name}:${expr(x.value)}'].join()})';
      case FunctionExpression():
        return function(e.function);
      case Let():
        final v = e.variable;
        final value = e.value;
        if (isConstant(value)) {
          constants.add(v);
          return expr(e.body);
        }
        if (value is VariableGet && name(value.variable) == '#') return expr(e.body);
        final reads = Reads(v);
        e.body.accept(reads);
        return reads.found
            ? '(let ${name(v)} ${expr(value)} ${expr(e.body)})'
            : '(seq ${expr(value)} ${expr(e.body)})';
      case BlockExpression():
        var open = 0;
        final s = StringBuffer();
        void add(Statement x) {
          if (x is Block) return x.statements.forEach(add);
          final v = x is VariableStatement ? x.declaration : null;
          s.write(v != null && name(v.variable) == '#' && v.initializer != null
              ? '(let # ${expr(v.initializer!)} '
              : '(seq ${x is ExpressionStatement ? expr(x.expression) : stmt(x)} ');
          open++;
        }

        e.body.statements.forEach(add);
        return '$s${expr(e.value)}${')' * open}';
      default:
        return '?${e.runtimeType}';
    }
  }

  String declaration(VariableDeclaration d) =>
      'var ${name(d.variable)} ${opt(d.initializer)};';

  String stmts(Iterable<Statement> l) => [
        for (final s in l)
          if (s is Block) stmts(s.statements) else if (s is! EmptyStatement) stmt(s),
      ].where((t) => t.isNotEmpty).join(' ');

  // A case without the `break` that ends it, written or not.
  String caseBody(Statement s) {
    var list = s is Block ? s.statements : [s];
    if (list.isNotEmpty && list.last is BreakStatement) {
      final target = (list.last as BreakStatement).target;
      if (labels.isNotEmpty && labels.last == target) {
        list = list.sublist(0, list.length - 1);
      }
    }
    return '{${stmts(list)}}';
  }

  String stmt(Statement s) {
    switch (s) {
      case ExpressionStatement():
        return '${expr(s.expression)};';
      case Block():
        return '{${stmts(s.statements)}}';
      case EmptyStatement():
        return '{}';
      case AssertStatement():
        return 'assert ${expr(s.condition)} ${opt(s.message)};';
      case LabeledStatement():
        labels.add(s);
        final t = stmt(s.body);
        labels.removeLast();
        return used.remove(s) ? 'label $t' : t;
      case BreakStatement():
        final at = labels.lastIndexOf(s.target);
        used.add(s.target);
        return 'break ${at < 0 ? '?' : labels.length - 1 - at};';
      case WhileStatement():
        return 'while ${expr(s.condition)} ${stmt(s.body)}';
      case DoStatement():
        return 'do ${stmt(s.body)} while ${expr(s.condition)};';
      case ForStatement():
        return 'for (${s.variableInitializations.map(declaration).join(' ')}) ${opt(s.condition)} (${exprs(s.updates).trimLeft()}) ${stmt(s.body)}';
      case ForInStatement():
        return 'for ${name(s.variable)} in ${expr(s.iterable)} ${stmt(s.body)}';
      case SwitchStatement():
        switches.add(s);
        final t = StringBuffer('switch ${expr(s.expression)} {');
        for (final c in s.cases) {
          t.write(' case${exprs(c.expressions)}${c.isDefault ? ' default' : ''}:${caseBody(c.body)}');
        }
        switches.removeLast();
        return '$t}';
      case ContinueSwitchStatement():
        return 'continue ${switches.last.cases.indexOf(s.target)};';
      case IfStatement():
        return 'if ${expr(s.condition)} ${stmt(s.then)}${s.otherwise == null ? '' : ' else ${stmt(s.otherwise!)}'}';
      case ReturnStatement():
        return 'return ${opt(s.expression)};';
      case TryFinally():
        final b = s.body;
        return '${b is TryCatch ? stmt(b) : 'try ${stmt(b)}'} finally ${stmt(s.finalizer)}';
      case TryCatch():
        return 'try ${stmt(s.body)}${[
          for (final c in s.catches)
            ' catch (${[for (final v in [c.exception, c.stackTrace]) if (v != null && name(v) != '#') name(v)].join(' ')}) ${stmt(c.body)}'
        ].join()}';
      case YieldStatement():
        return 'yield ${expr(s.expression)};';
      case FunctionDeclaration():
        return 'def ${name(s.variable)} ${function(s.function)}';
      case VariableStatement():
        return declaration(s.declaration);
      default:
        return '?${s.runtimeType}';
    }
  }
}
