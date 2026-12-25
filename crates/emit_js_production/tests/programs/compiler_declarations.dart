// The names the compiler declares: each one as a string, or `absent`.
const names = {
  'assertions': String.fromEnvironment('dart.web.assertions_enabled', defaultValue: 'absent'),
  'dart2js': String.fromEnvironment('dart.tool.dart2js', defaultValue: 'absent'),
  'minify': String.fromEnvironment('dart.tool.dart2js.minify', defaultValue: 'absent'),
  'primitives': String.fromEnvironment('dart.tool.dart2js.primitives:trust', defaultValue: 'absent'),
  'types': String.fromEnvironment('dart.tool.dart2js.types:trust', defaultValue: 'absent'),
  'rti': String.fromEnvironment('dart.tool.dart2js.disable_rti_optimization', defaultValue: 'absent'),
  'dartdevc': String.fromEnvironment('dart.tool.dartdevc', defaultValue: 'absent'),
  'user': String.fromEnvironment('user', defaultValue: 'absent'),
};
const bool checked = !bool.fromEnvironment('dart.tool.dart2js.types:trust');

void main() {
  names.forEach((name, value) => print('$name: $value'));
  print(const bool.hasEnvironment('dart.tool.dart2js'));
  print(checked);
}
