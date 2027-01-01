// The inference through `FutureOr<T>?`, and what is left of it without the future.
import 'dart:async';
void one<T>(FutureOr<T>? x) => print(T);
void list<T>(List<FutureOr<T>?> x) => print(T);
void rest(FutureOr<int>? x) {
  if (x is! Future) print([x] is List<int?>);
}

void tests(Object? v) {
  print([v is FutureOr<Object?>, v is FutureOr<dynamic>, v is FutureOr<void>, v is FutureOr<Object>, v is FutureOr<int?>]);
  if (v case FutureOr<Object?> x) print(x);
  if ((v, 1) case (FutureOr<dynamic> x, 1)) print(x as FutureOr<Object?>);
}

void p<T>(List<FutureOr<T>?> a) => print(T);
void main(){
  p(<dynamic>[]);
  p(<Never>[]);
  p(<Null>[]);
  p(<Object?>[]);
  p(<Object>[]);
  p(<void>[]);
  p(<int?>[]);
  p(<FutureOr<Null>>[]);
  p(<FutureOr<int?>>[]);
  p(<FutureOr<int>?>[]);
  p(<Future<Never>>[]);
  p(<Future<int?>?>[]);
  p(<FutureOr<void>>[]);
  p(<FutureOr<dynamic>>[]);
  p(<FutureOr<Object>>[]);
  p(<FutureOr<Never>>[]);
  p(<FutureOr<Future<int>>>[]);
  p(<Future<int>>[]);
  p(<FutureOr<FutureOr<num>?>>[]);
  p(<Future<Null>>[]);
  p(<Future<FutureOr<String>>>[]);
  int? x;
  one(x);
  one(Future.value(x));
  list(<int?>[]);
  rest(1);
  tests(1);
  tests('a');
  tests(null);
}
