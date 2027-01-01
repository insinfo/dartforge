// A cast written inside a text runs: it fails where the value is not of the
// type, also when the compiler knows the value.
class C<T> {
  String plain() => '${null as T}';
  String chosen() => '${true ? null as T : 1}';
  String two() => 'x${(null as T)}y${'z${1 as T}'}';
  String equal() => '${(null as T) == null} ${(1 as dynamic) == 1}';
  String same() => '${identical(null as T, null)} ${identical(null as T, 1)}';
  String nothing() => '${(null as List<T>) == null}';
  String chosenLate() => '${false ? null as T : 1} ${(null as T) == null || true}';
}

String run(Object? Function() f) {
  try {
    return 'value ${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

const Object text = 'a';
const Object? none = null;

void main() {
  print(run(() => '${null as int}'));
  print(run(() => '${null as int?}'));
  print(run(() => '${none as String}'));
  print(run(() => '${text as int}'));
  print(run(() => '${text as String}'));
  print(run(() => '${1 as dynamic}'));
  print(run(() => 'x${(null as dynamic) as bool}y'));
  print(run(() => '${(1 as num) as double}'));
  print(run(() => '${(1 as num) as int}'));
  print(run(() => '${3 as double}'));
  print(run(() => '${null as Object} ${null as Null}'));
  print(run(() => 'a' 'b${null as int}c'));
  print(run(() => 'a${-(null as int)}'));
  print(run(() => 'a${(null as int) + 1}'));
  print(run(() => 'a${'b${text as int}'}'));
  print(run(() => 'a${(text as String) + 'c'}'));
  const fine = 1 as num;
  const folded = '${1 as num} $fine ${text as String}';
  print(run(() => '$folded $fine ${fine as int} ${fine as Object?}'));
  print(run(() => '${fine as double}'));
  print(identical(folded, '1 1 a'));
  for (final c in [C<int>(), C<int?>(), C<Object>(), C<String>(), C<dynamic>()]) {
    print([run(c.plain), run(c.chosen), run(c.two)]);
    print([run(c.equal), run(c.same), run(c.nothing), run(c.chosenLate)]);
  }
  print(run(() => '${new int.fromEnvironment('missing', defaultValue: null as int)}'));
  print(run(() => '${int.fromEnvironment('missing', defaultValue: none as int)}'));
  print(run(() => '${const int.fromEnvironment('missing', defaultValue: 4 as int)}'));
  print(run(() => '${(1 as int) << 2147483648}'));
  print(run(() => many<int>().length));
  print(run(() => many<String>().length));
  print(run(() => pairs<int>().length));
  print(run(() => pairs<String>().length));
}

/// More elements than one function makes at once.
List<Object?> many<T>() => [
  '${0 as T}', '${1 as T}', '${2 as T}', '${3 as T}', '${4 as T}', '${5 as T}', '${6 as T}', '${7 as T}',
  '${8 as T}', '${9 as T}', '${10 as T}', '${11 as T}', '${12 as T}', '${13 as T}', '${14 as T}', '${15 as T}',
  '${16 as T}', '${17 as T}', '${18 as T}', '${19 as T}', '${20 as T}', '${21 as T}', '${22 as T}', '${23 as T}',
  '${24 as T}', '${25 as T}', '${26 as T}', '${27 as T}', '${28 as T}', '${29 as T}', '${30 as T}', '${31 as T}',
  '${32 as T}', '${33 as T}', '${34 as T}', '${35 as T}', '${36 as T}', '${37 as T}', '${38 as T}', '${39 as T}',
  '${40 as T}', '${41 as T}', '${42 as T}', '${43 as T}', '${44 as T}', '${45 as T}', '${46 as T}', '${47 as T}',
  '${48 as T}', '${49 as T}', '${50 as T}', '${51 as T}', '${52 as T}', '${53 as T}', '${54 as T}', '${55 as T}',
  '${56 as T}', '${57 as T}', '${58 as T}', '${59 as T}', '${60 as T}', '${61 as T}', '${62 as T}', '${63 as T}',
  '${64 as T}', '${65 as T}', '${66 as T}', '${67 as T}', '${68 as T}', '${69 as T}', '${70 as T}', '${71 as T}',
  '${72 as T}', '${73 as T}', '${74 as T}', '${75 as T}', '${76 as T}', '${77 as T}', '${78 as T}', '${79 as T}',
  '${80 as T}', '${81 as T}', '${82 as T}', '${83 as T}', '${84 as T}', '${85 as T}', '${86 as T}', '${87 as T}',
  '${88 as T}', '${89 as T}', '${90 as T}', '${91 as T}', '${92 as T}', '${93 as T}', '${94 as T}', '${95 as T}',
  '${96 as T}', '${97 as T}', '${98 as T}', '${99 as T}', '${100 as T}', '${101 as T}', '${102 as T}', '${103 as T}',
  '${104 as T}', '${105 as T}', '${106 as T}', '${107 as T}', '${108 as T}', '${109 as T}', '${110 as T}', '${111 as T}',
  '${112 as T}', '${113 as T}', '${114 as T}', '${115 as T}', '${116 as T}', '${117 as T}', '${118 as T}', '${119 as T}',
  '${120 as T}', '${121 as T}', '${122 as T}', '${123 as T}', '${124 as T}', '${125 as T}', '${126 as T}', '${127 as T}',
  '${128 as T}', '${129 as T}', '${130 as T}', '${131 as T}', '${132 as T}', '${133 as T}', '${134 as T}', '${135 as T}',
  '${136 as T}', '${137 as T}', '${138 as T}', '${139 as T}', '${140 as T}', '${141 as T}', '${142 as T}', '${143 as T}',
  '${144 as T}', '${145 as T}', '${146 as T}', '${147 as T}', '${148 as T}', '${149 as T}', '${150 as T}', '${151 as T}',
  '${152 as T}', '${153 as T}', '${154 as T}', '${155 as T}', '${156 as T}', '${157 as T}', '${158 as T}', '${159 as T}',
  '${160 as T}', '${161 as T}', '${162 as T}', '${163 as T}', '${164 as T}', '${165 as T}', '${166 as T}', '${167 as T}',
  '${168 as T}', '${169 as T}', '${170 as T}', '${171 as T}', '${172 as T}', '${173 as T}', '${174 as T}', '${175 as T}',
  '${176 as T}', '${177 as T}', '${178 as T}', '${179 as T}', '${180 as T}', '${181 as T}', '${182 as T}', '${183 as T}',
  '${184 as T}', '${185 as T}', '${186 as T}', '${187 as T}', '${188 as T}', '${189 as T}', '${190 as T}', '${191 as T}',
  '${192 as T}', '${193 as T}', '${194 as T}', '${195 as T}', '${196 as T}', '${197 as T}', '${198 as T}', '${199 as T}',
  '${200 as T}', '${201 as T}', '${202 as T}', '${203 as T}', '${204 as T}', '${205 as T}', '${206 as T}', '${207 as T}',
  '${208 as T}', '${209 as T}', '${210 as T}', '${211 as T}', '${212 as T}', '${213 as T}', '${214 as T}', '${215 as T}',
  '${216 as T}', '${217 as T}', '${218 as T}', '${219 as T}', '${220 as T}', '${221 as T}', '${222 as T}', '${223 as T}',
  '${224 as T}', '${225 as T}', '${226 as T}', '${227 as T}', '${228 as T}', '${229 as T}', '${230 as T}', '${231 as T}',
  '${232 as T}', '${233 as T}', '${234 as T}', '${235 as T}', '${236 as T}', '${237 as T}', '${238 as T}', '${239 as T}',
  '${240 as T}', '${241 as T}', '${242 as T}', '${243 as T}', '${244 as T}', '${245 as T}', '${246 as T}', '${247 as T}',
  '${248 as T}', '${249 as T}', '${250 as T}', '${251 as T}', '${252 as T}', '${253 as T}', '${254 as T}', '${255 as T}',
  '${256 as T}', '${257 as T}', '${258 as T}', '${259 as T}', '${260 as T}', '${261 as T}', '${262 as T}', '${263 as T}',
];

Map<Object?, Object?> pairs<T>() => {
  0: [0 as T], 1: [1 as T], 2: [2 as T], 3: [3 as T], 4: [4 as T], 5: [5 as T], 6: [6 as T], 7: [7 as T],
  8: [0 as T], 9: [1 as T], 10: [2 as T], 11: [3 as T], 12: [4 as T], 13: [5 as T], 14: [6 as T], 15: [7 as T],
  16: [0 as T], 17: [1 as T], 18: [2 as T], 19: [3 as T], 20: [4 as T], 21: [5 as T], 22: [6 as T], 23: [7 as T],
  24: [0 as T], 25: [1 as T], 26: [2 as T], 27: [3 as T], 28: [4 as T], 29: [5 as T], 30: [6 as T], 31: [7 as T],
  32: [0 as T], 33: [1 as T], 34: [2 as T], 35: [3 as T], 36: [4 as T], 37: [5 as T], 38: [6 as T], 39: [7 as T],
  40: [0 as T], 41: [1 as T], 42: [2 as T], 43: [3 as T], 44: [4 as T], 45: [5 as T], 46: [6 as T], 47: [7 as T],
  48: [0 as T], 49: [1 as T], 50: [2 as T], 51: [3 as T], 52: [4 as T], 53: [5 as T], 54: [6 as T], 55: [7 as T],
  56: [0 as T], 57: [1 as T], 58: [2 as T], 59: [3 as T], 60: [4 as T], 61: [5 as T], 62: [6 as T], 63: [7 as T],
  64: [0 as T], 65: [1 as T], 66: [2 as T], 67: [3 as T], 68: [4 as T], 69: [5 as T], 70: [6 as T], 71: [7 as T],
  72: [0 as T], 73: [1 as T], 74: [2 as T], 75: [3 as T], 76: [4 as T], 77: [5 as T], 78: [6 as T], 79: [7 as T],
  80: [0 as T], 81: [1 as T], 82: [2 as T], 83: [3 as T], 84: [4 as T], 85: [5 as T], 86: [6 as T], 87: [7 as T],
  88: [0 as T], 89: [1 as T], 90: [2 as T], 91: [3 as T], 92: [4 as T], 93: [5 as T], 94: [6 as T], 95: [7 as T],
  96: [0 as T], 97: [1 as T], 98: [2 as T], 99: [3 as T], 100: [4 as T], 101: [5 as T], 102: [6 as T], 103: [7 as T],
  104: [0 as T], 105: [1 as T], 106: [2 as T], 107: [3 as T], 108: [4 as T], 109: [5 as T], 110: [6 as T], 111: [7 as T],
  112: [0 as T], 113: [1 as T], 114: [2 as T], 115: [3 as T], 116: [4 as T], 117: [5 as T], 118: [6 as T], 119: [7 as T],
  120: [0 as T], 121: [1 as T], 122: [2 as T], 123: [3 as T], 124: [4 as T], 125: [5 as T], 126: [6 as T], 127: [7 as T],
  128: [0 as T], 129: [1 as T], 130: [2 as T], 131: [3 as T], 132: [4 as T], 133: [5 as T], 134: [6 as T], 135: [7 as T],
  136: [0 as T], 137: [1 as T], 138: [2 as T], 139: [3 as T], 140: [4 as T], 141: [5 as T], 142: [6 as T], 143: [7 as T],
  144: [0 as T], 145: [1 as T], 146: [2 as T], 147: [3 as T], 148: [4 as T], 149: [5 as T], 150: [6 as T], 151: [7 as T],
  152: [0 as T], 153: [1 as T], 154: [2 as T], 155: [3 as T], 156: [4 as T], 157: [5 as T], 158: [6 as T], 159: [7 as T],
  160: [0 as T], 161: [1 as T], 162: [2 as T], 163: [3 as T], 164: [4 as T], 165: [5 as T], 166: [6 as T], 167: [7 as T],
  168: [0 as T], 169: [1 as T], 170: [2 as T], 171: [3 as T], 172: [4 as T], 173: [5 as T], 174: [6 as T], 175: [7 as T],
  176: [0 as T], 177: [1 as T], 178: [2 as T], 179: [3 as T], 180: [4 as T], 181: [5 as T], 182: [6 as T], 183: [7 as T],
  184: [0 as T], 185: [1 as T], 186: [2 as T], 187: [3 as T], 188: [4 as T], 189: [5 as T], 190: [6 as T], 191: [7 as T],
  192: [0 as T], 193: [1 as T], 194: [2 as T], 195: [3 as T], 196: [4 as T], 197: [5 as T], 198: [6 as T], 199: [7 as T],
  200: [0 as T], 201: [1 as T], 202: [2 as T], 203: [3 as T], 204: [4 as T], 205: [5 as T], 206: [6 as T], 207: [7 as T],
  208: [0 as T], 209: [1 as T], 210: [2 as T], 211: [3 as T], 212: [4 as T], 213: [5 as T], 214: [6 as T], 215: [7 as T],
  216: [0 as T], 217: [1 as T], 218: [2 as T], 219: [3 as T], 220: [4 as T], 221: [5 as T], 222: [6 as T], 223: [7 as T],
  224: [0 as T], 225: [1 as T], 226: [2 as T], 227: [3 as T], 228: [4 as T], 229: [5 as T], 230: [6 as T], 231: [7 as T],
  232: [0 as T], 233: [1 as T], 234: [2 as T], 235: [3 as T], 236: [4 as T], 237: [5 as T], 238: [6 as T], 239: [7 as T],
  240: [0 as T], 241: [1 as T], 242: [2 as T], 243: [3 as T], 244: [4 as T], 245: [5 as T], 246: [6 as T], 247: [7 as T],
  248: [0 as T], 249: [1 as T], 250: [2 as T], 251: [3 as T], 252: [4 as T], 253: [5 as T], 254: [6 as T], 255: [7 as T],
  256: [0 as T], 257: [1 as T], 258: [2 as T], 259: [3 as T], 260: [4 as T], 261: [5 as T], 262: [6 as T], 263: [7 as T],
};
