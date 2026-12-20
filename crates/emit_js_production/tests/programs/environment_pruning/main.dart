// What only a dead branch reaches leaves the file: the conditions come from
// the compilation's definitions, as in ngx_next's `ngDevModeEnabled`.
const bool developing = !bool.fromEnvironment('app.prod');
const String flavor = String.fromEnvironment('app.flavor', defaultValue: 'web');
const int level = int.fromEnvironment('app.level', defaultValue: 1);

class Settings {
  static const bool tracing = bool.fromEnvironment('app.trace');
}

class DevelopmentTools {
  void install() => print('development tools');
}

class FlavorTools {
  void install() => print('desktop flavor');
}

class LevelTools {
  void install() => print('level two');
}

class TracingTools {
  void install() => print('tracing');
}

void main() {
  if (developing) DevelopmentTools().install();
  if (flavor == 'desktop') FlavorTools().install();
  if (level == 2 && !developing) LevelTools().install();
  if (developing && Settings.tracing) TracingTools().install();
  if (const bool.hasEnvironment('app.prod')) print('declared');
  print('done');
}
