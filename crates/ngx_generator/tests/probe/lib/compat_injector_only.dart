// A library that has no annotated class, only an injector.
import 'package:ngx_next/compat/ngdart/angular.dart';

import 'compat_services.dart' as s;

@GenerateInjector([s.storeModule])
final InjectorFactory onlyInjector = throw UnimplementedError();
