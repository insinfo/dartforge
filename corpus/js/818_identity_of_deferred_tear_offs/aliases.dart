class G<X> { G.named(); factory G.make() => G<X>.named(); factory G.other() = G<X>.named; }
class P<X, Y> { P.named(); }
typedef Swap<X, Y> = P<Y, X>;
typedef Same<X> = G<X>;
extension type Box<X>(X x) { Box.named(this.x); }
