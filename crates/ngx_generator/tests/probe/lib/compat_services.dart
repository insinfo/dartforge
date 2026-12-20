// Providers of the AngularDart dialect that another library uses.
import 'package:ngx_next/compat/ngdart/angular.dart';

const title = OpaqueToken<String>('title');
const names = MultiToken<String>('names');

class Clock {}

class SystemClock implements Clock {
  SystemClock(@Optional() @SkipSelf() this.parent);

  final Clock? parent;
}

class Store {
  Store(this.clock, @title this.name, [@Optional() this.backup, this.size = 3]);

  final Clock clock;
  final String name;
  final Store? backup;
  final int size;
}

Store openStore(Clock clock, @names List<String> all, {bool lazy = false}) => Store(clock, all.first);

String joinNames(@Inject(names) List<String> all, @Self() @Host() Store store) => all.join();

const baseModule = Module(provide: [ClassProvider(Clock, useClass: SystemClock), ValueProvider.forToken(title, 'base')]);

const storeModule = Module(
  include: [baseModule],
  provide: [
    FactoryProvider(Store, openStore),
    ValueProvider.forToken(names, 'a'),
  ],
);
