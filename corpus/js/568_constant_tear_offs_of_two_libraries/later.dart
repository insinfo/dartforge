// Loaded late: its constants are those of the parts already running.
import 'shapes.dart' as s;

const Object box = s.Box.new;
const Object mixed = s.Mixed.new;
const Object number = s.NumberBox.new;
const Object ints = s.Box<int>.new;
const Object top = s.top<int>;
const holder = s.Holder(s.Mixed.new);

/// Only this library writes these two.
const Object names = s.MixedBox<String>.new;
Object namesAgain() => s.MixedBox<String>.new;

String which(Object? f) => switch (f) {
      const (s.Box.new) => 'Box.new',
      const (s.Box<int>.new) => 'Box<int>.new',
      const (s.Mixed.new) => 'Mixed.new',
      const (s.NumberBox.new) => 'NumberBox.new',
      const (s.top<int>) => 'top<int>',
      _ => 'another',
    };
