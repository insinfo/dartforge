class A { final int v; const A(this.v); }
void main() {
  for (@A(0)   var i=0;i<1;i++) {print(i);}
  for (  @A(0) @A(1) final   x in [1]) print(x);
  for (@A(0) final (a,b) in [(1,2)]) {print(a+b);}
  for (@A(0) var (a,b)=(0,1);a<b;a++) {print(a);}
  print([for (@A(0) var i=0;i<1;i++) i, for (@A(0) final x in [1]) x,
   for (@A(0) final (a,b) in [(1,2)]) a+b, for (@A(0) var (a,b)=(0,1);a<b;a++) a]);
  for (@A(1000000000000000000) @A(1000000000000000000) var iiiiiiiiiiiiiiiiiiii = 0; iiiiiiiiiiiiiiiiiiii < 1; iiiiiiiiiiiiiiiiiiii++) {}
  for (@A(1000000000000000000) @A(1000000000000000000) final int iiiiiiiiiiiiiiiiiiii in <int>[1, 2, 3, 4]) {}
}
