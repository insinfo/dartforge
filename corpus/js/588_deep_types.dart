// The least upper bound of types nested deeper than the old limits.
typedef A<T> = List<List<List<T>>>;
typedef B<T> = A<A<A<A<T>>>>;
typedef C<T> = B<B<B<T>>>;
typedef D<T> = List<A<A<A<A<A<A<A<A<A<A<T>>>>>>>>>>>;
void main() {
  print([C<int>.empty(), C<String>.empty()] is List<C<Object>>);
  print([D<int>.empty(), D<String>.empty()] is List<D<Object>>);
}
