import 'dart:typed_data';

const k = <int>[
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

int rotr(int x, int n) => ((x >> n) | (x << (32 - n))) & 0xffffffff;

class Sha256 {
  final Uint32List h = Uint32List(8);
  final Uint32List w = Uint32List(64);
  final Uint8List block = Uint8List(64);

  void reset() {
    h[0] = 0x6a09e667; h[1] = 0xbb67ae85; h[2] = 0x3c6ef372; h[3] = 0xa54ff53a;
    h[4] = 0x510e527f; h[5] = 0x9b05688c; h[6] = 0x1f83d9ab; h[7] = 0x5be0cd19;
  }

  void compress(Uint8List data, int at) {
    for (var i = 0; i < 16; i++) {
      final j = at + i * 4;
      w[i] = (data[j] << 24) | (data[j + 1] << 16) | (data[j + 2] << 8) | data[j + 3];
    }
    for (var i = 16; i < 64; i++) {
      final a = w[i - 15], b = w[i - 2];
      final s0 = rotr(a, 7) ^ rotr(a, 18) ^ (a >> 3);
      final s1 = rotr(b, 17) ^ rotr(b, 19) ^ (b >> 10);
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) & 0xffffffff;
    }
    var a = h[0], b = h[1], c = h[2], d = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];
    for (var i = 0; i < 64; i++) {
      final s1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
      final ch = (e & f) ^ (~e & g);
      final t1 = (hh + s1 + ch + k[i] + w[i]) & 0xffffffff;
      final s0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
      final maj = (a & b) ^ (a & c) ^ (b & c);
      final t2 = (s0 + maj) & 0xffffffff;
      hh = g; g = f; f = e; e = (d + t1) & 0xffffffff;
      d = c; c = b; b = a; a = (t1 + t2) & 0xffffffff;
    }
    h[0] += a; h[1] += b; h[2] += c; h[3] += d; h[4] += e; h[5] += f; h[6] += g; h[7] += hh;
  }

  Uint8List digest(Uint8List data) {
    reset();
    var i = 0;
    for (; i + 64 <= data.length; i += 64) compress(data, i);
    final n = data.length - i;
    block.fillRange(0, 64, 0);
    block.setRange(0, n, data, i);
    block[n] = 0x80;
    if (n >= 56) {
      compress(block, 0);
      block.fillRange(0, 64, 0);
    }
    ByteData.sublistView(block).setUint64(56, data.length * 8);
    compress(block, 0);
    final out = Uint8List(32);
    for (var j = 0; j < 8; j++) {
      out[j * 4] = h[j] >> 24; out[j * 4 + 1] = h[j] >> 16; out[j * 4 + 2] = h[j] >> 8; out[j * 4 + 3] = h[j];
    }
    return out;
  }
}

Uint8List hmac(Sha256 s, Uint8List key, Uint8List message) {
  final inner = Uint8List(64 + message.length), outer = Uint8List(96);
  for (var i = 0; i < 64; i++) {
    final b = i < key.length ? key[i] : 0;
    inner[i] = b ^ 0x36;
    outer[i] = b ^ 0x5c;
  }
  inner.setRange(64, 64 + message.length, message);
  outer.setRange(64, 96, s.digest(inner));
  return s.digest(outer);
}

Uint8List pbkdf2(Uint8List password, Uint8List salt, int rounds) {
  final s = Sha256();
  final first = Uint8List(salt.length + 4)..setRange(0, salt.length, salt);
  first[salt.length + 3] = 1;
  var u = hmac(s, password, first);
  final out = Uint8List.fromList(u);
  for (var i = 1; i < rounds; i++) {
    u = hmac(s, password, u);
    for (var j = 0; j < 32; j++) out[j] ^= u[j];
  }
  return out;
}

void main() {
  final p = Uint8List.fromList('password'.codeUnits), salt = Uint8List.fromList('salt'.codeUnits);
  final big = Uint8List(1 << 20);
  for (var i = 0; i < big.length; i++) big[i] = i * 7;
  void time(String name, Uint8List Function() body) {
    var best = 1 << 60;
    late Uint8List r;
    for (var i = 0; i < 7; i++) {
      final w = Stopwatch()..start();
      r = body();
      if (w.elapsedMicroseconds < best) best = w.elapsedMicroseconds;
    }
    print('$name ${best} us ${r.map((b) => b.toRadixString(16).padLeft(2, '0')).join()}');
  }

  time('pbkdf2', () => pbkdf2(p, salt, 4096));
  time('sha256', () => Sha256().digest(big));
}
