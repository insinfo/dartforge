// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 99 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
StackOverflowError var0 = StackOverflowError();
Endian var1 = (Endian.big);
Endian? var2 = null;
ByteData var3 = ByteData(30);
ByteData? var4 = ByteData(18);
Int8List var5 = Int8List(30);
Int8List? var6 = Int8List(5);
Uint8List var7 = Uint8List(26);
Uint8List? var8 = Uint8List.fromList(Int8List(43));
Uint8ClampedList var9 = Uint8ClampedList.fromList(Uint64List(47));
Uint8ClampedList? var10 = Uint8ClampedList(44);
Int16List var11 = Int16List.fromList(Uint8ClampedList(33));
Int16List? var12 = Int16List(36);
Uint16List var13 = Uint16List.fromList(Uint16List(32));
Uint16List? var14 = Uint16List.fromList(Uint8List.fromList(Uint8ClampedList.fromList(Uint8ClampedList.fromList(Uint16List(10)))));
Int32List var15 = Int32List(1);
Int32List? var16 = Int32List.fromList(Int64List(23));
Uint32List var17 = Uint32List.fromList(Uint16List(49));
Uint32List? var18 = Uint32List.fromList(Int8List(49));
Int64List var19 = Int64List.fromList(<int>[...<int>[42, 12, -50]]);
Int64List? var20 = new Int64List(45);
Uint64List var21 = Uint64List.fromList(Uint8List.fromList(<int>[46, -76, -36]));
Uint64List? var22 = Uint64List.fromList(Uint16List.fromList(Uint8List.fromList(Uint32List.fromList(<int>[0]))));
Float32List var23 = Float32List(15);
Float32List? var24 = Float32List(7);
Float64List var25 = Float64List(20);
Float64List? var26 = Float64List(40);
Float32x4List var27 = new Float32x4List(11);
Float32x4List? var28 = new Float32x4List(13);
Int32x4List var29 = Int32x4List(3);
Int32x4List? var30 = Int32x4List(13);
Float64x2List var31 = Float64x2List(29);
Float64x2List? var32 = Float64x2List(21);
Float32x4 var33 = Float32x4.fromFloat64x2(Float64x2.zero());
Float32x4? var34 = Float32x4.splat(0.40699021202737085);
Int32x4 var35 = Int32x4(48, 6, 48, 22);
Int32x4? var36 = Int32x4.fromFloat32x4Bits(new Float32x4(0.18904324159593144, 0.07965581279666611, 0.003346018418695418, 0.2800690207285226));
Float64x2 var37 = new Float64x2(0.46219815862047375, 0.7450643034383689);
Float64x2? var38 = Float64x2.splat(0.8120448800390642);
Deprecated var39 = Deprecated('QTJUt');
Deprecated? var40 = Deprecated('M-1');
bool var41 = false;
bool? var42 = true;
double var43 = 0.6818277353672005;
double? var44 = 0.373245211071909;
Duration var45 = Duration();
Duration? var46 = Duration();
Error var47 = Error();
Error? var48 = Error();
AssertionError var49 = new AssertionError(22);
AssertionError? var50 = AssertionError(2);
TypeError var51 = TypeError();
TypeError? var52 = TypeError();
ArgumentError var53 = ArgumentError.notNull('#RQPU');
ArgumentError? var54 = ArgumentError.value(4, '4', 5);
RangeError var55 = RangeError.value(0.2755146025277484, '!', 'IOV50');
RangeError? var56 = RangeError(0);
IndexError var57 = IndexError.withLength(10, 8);
IndexError? var58 = IndexError(46, 41, 'c\u2665W', '1', 34);
UnsupportedError var59 = UnsupportedError('\u{1f600}#s');
UnsupportedError? var60 = new UnsupportedError('-)N7tLx');
UnimplementedError var61 = UnimplementedError('\u2665o73Xtt');
UnimplementedError? var62 = UnimplementedError('tFa');
StateError var63 = StateError('Eyw');
StateError? var64 = StateError('pHFc');
ConcurrentModificationError var65 = new ConcurrentModificationError(23);
ConcurrentModificationError? var66 = ConcurrentModificationError(34);
StackOverflowError var67 = StackOverflowError();
StackOverflowError? var68 = StackOverflowError();
Exception var69 = Exception(4);
Exception? var70 = Exception(14);
FormatException var71 = FormatException('', 33, 1);
FormatException? var72 = FormatException('\u{1f600}7Fb', 22, 19);
IntegerDivisionByZeroException var73 = new IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var74 = IntegerDivisionByZeroException();
int var75 = -17;
int? var76 = 6;
Null var77 = null;
Null? var78 = null;
num var79 = 0.3976149514522346;
num? var80 = 9007199254740991;
RegExp var81 = new RegExp('');
RegExp? var82 = RegExp('tMZjSvY');
String var83 = 'X0dprm)';
String? var84 = '\u{1f600}iBS-';
Runes var85 = Runes('(wMj#C');
Runes? var86 = Runes('KAt3z');
RuneIterator var87 = RuneIterator('');
RuneIterator? var88 = new RuneIterator('Cv29B');
StringBuffer var89 = StringBuffer(34);
StringBuffer? var90 = StringBuffer(29);
Symbol var91 = Symbol('\u2665o9q#');
Symbol? var92 = new Symbol('!6 Uqc');
List<bool> var93 = <bool>[true, false];
List<bool>? var94 = <bool>[true, true, true, true, false];
List<double> var95 = Float64List(5);
List<double>? var96 = Float32List.fromList(Float64List.fromList(Float64List.fromList(Float32List(3))));
List<int> var97 = Uint8ClampedList(38);
List<int>? var98 = Uint8List(11);
List<String> var99 = <String>['IRZC', '4C\u{1f600}WR'];
List<String>? var100 = <String>['mquF&'];
Set<bool> var101 = <bool>{true, false, true, false};
Set<bool>? var102 = <bool>{true, false, true};
Set<double> var103 = <double>{0.5063874395080205, 0.5191675245195749, 0.5661088891640218, 0.7738148466970116, 0.7412166903440363};
Set<double>? var104 = <double>{0.7265600529511105};
Set<int> var105 = <int>{if (true)-40
else 18, 6442450944};
Set<int>? var106 = <int>{-4294967296, -14, -42, -55};
Set<String> var107 = <String>{'3\u2665OT\u{1f600}I)', 'Vb2\u2665Vmq'};
Set<String>? var108 = <String>{'Bv\u{1f600}\u{1f600}W', 'bp', 'uve', '9DQ#zT', 'h1@'};
Expando<bool> var109 = Expando<bool>('');
Expando<bool>? var110 = Expando<bool>('\u{1f600}qjPPS!');
Expando<double> var111 = Expando<double>('g');
Expando<double>? var112 = Expando<double>('ul2');
Expando<int> var113 = Expando<int>('V\u{1f600}K');
Expando<int>? var114 = Expando<int>('0tRkcy');
Expando<String> var115 = Expando<String>('Z\u{1f600}');
Expando<String>? var116 = new Expando<String>(' ');
WeakReference<bool> var117 = WeakReference<bool>(false);
WeakReference<bool>? var118 = WeakReference<bool>(true);
WeakReference<double> var119 = WeakReference<double>(0.45471425977973323);
WeakReference<double>? var120 = WeakReference<double>(0.6564083658566051);
WeakReference<int> var121 = WeakReference<int>(43);
WeakReference<int>? var122 = WeakReference<int>(41);
WeakReference<String> var123 = WeakReference<String>('\u{1f600}');
WeakReference<String>? var124 = new WeakReference<String>('');
Map<bool, bool> var125 = <bool,bool>{
  true : true,
  false : true,
  false : false,
  false : true,
  false : true,
  false : true
};
Map<bool, bool>? var126 = <bool,bool>{
  true : true,
  false : true
};
Map<bool, double> var127 = <bool,double>{
  true : 0.4490278211372445,
  false : 0.0033016012497824043,
  false : 0.8656569003652755
};
Map<bool, double>? var128 = <bool,double>{
  false : 0.39210834729194244,
  true : 0.674641034822603,
  false : 0.42162946309642635
};
Map<bool, int> var129 = <bool,int>{
  false : 23,
  true : -58,
  false : 4294967296,
  false : 9007199254740991
};
Map<bool, int>? var130 = <bool,int>{
  false : 10,
  true : 30,
  true : 36
};
Map<bool, String> var131 = <bool,String>{
  false : 'oImKmZ',
  true : '',
  true : '',
  false : '\u26659@2'
};
Map<bool, String>? var132 = <bool,String>{
  true : '06vy(9'
};
Map<double, bool> var133 = <double,bool>{
  0.440365049516963 : true,
  0.2355677705364685 : false,
  0.9343105071380922 : true
};
Map<double, bool>? var134 = <double,bool>{
  0.46773752576512484 : true,
  0.15822326317408064 : true,
  0.33156129776608256 : true,
  0.6826210824323433 : true,
  0.7385533531945834 : false
};
Map<double, double> var135 = <double,double>{
  0.22262348764930295 : 0.5941827605483453,
  0.7114979345370128 : 0.5479269338092668,
  0.06988579651617166 : 0.8454154925881632,
  0.5489044667208943 : 0.3981129838979426,
  0.24720804674381613 : 0.7328004522333764,
  0.2873755920648029 : 0.6602418442095159
};
Map<double, double>? var136 = <double,double>{
  0.9593595590542993 : 0.10862288776263829,
  0.5210674858928042 : 0.1330534268436352,
  0.6366922605534007 : 0.6401634829651549
};
Map<double, int> var137 = <double,int>{
  0.7090701810823478 : 6442450945,
  0.44715353885607023 : -3,
  0.7220861486684813 : -38,
  0.3649163164654501 : -77,
  0.8614603686512119 : 47
};
Map<double, int>? var138 = <double,int>{
  0.4922494682298961 : 19
};
Map<double, String> var139 = <double,String>{
  0.8410137515854077 : '',
  0.14252897572382783 : 'u20Ts'
};
Map<double, String>? var140 = <double,String>{
  0.6375599374692307 : '\u2665',
  0.01991357162088414 : 'F\u2665n\u{1f600}'
};
Map<int, bool> var141 = <int,bool>{
  43 : false
};
Map<int, bool>? var142 = null;
Map<int, double> var143 = <int,double>{
  4294967295 : 0.7154814527766337,
  -46 : 0.7416285384079092,
  11 : 0.657574727404638,
  -25 : 0.1320760938522504,
  17 : 0.5046632207135962,
  -77 : 0.7486738087197043
};
Map<int, double>? var144 = <int,double>{
  -13 : 0.7878264442054489,
  8 : 0.6963115233496308,
  18 : 0.7781937857551083
};
Map<int, int> var145 = <int,int>{
  -84 : -62,
  -32 : -46,
  -85 : -22,
  -83 : 20
};
Map<int, int>? var146 = <int,int>{
  -9007199254740992 : -88
};
Map<int, String> var147 = <int,String>{
  2147483648 : 'PJuTSc',
  -60 : 'I',
  ...<int,String>{
    6442450945 : 'f(#w&H\u2665',
    -92 : '!\u2665ss'
  },
  24 : 'Rk3y\u{1f600}',
  for (int loc0 in <int>{0, 9, -59, -34})
  24 : 'kg\u2665xxTf',
  -51 : 'U'
};
Map<int, String>? var148 = <int,String>{
  if (true)  45 : '\u2665x'
  else   19 : 'csS-vi'
};
Map<String, bool> var149 = <String,bool>{
  'X' : false,
  'A' : false,
  'Y' : false,
  '\u2665XS5g' : false,
  '\u2665e' : false
};
Map<String, bool>? var150 = <String,bool>{
  'M' : false,
  'mjD1S\u{1f600}' : true,
  '\u2665!\u2665Se5M' : false,
  'JPhp' : false
};
Map<String, double> var151 = <String,double>{
  '4C@e0' : 0.9115416040459917,
  '' : 0.9974873214981864,
  'XVr60' : 0.0147208837153604,
  'D JSYw' : 0.9401129263100939,
  's' : 0.4668128356157456,
  '@' : 0.982450398357874
};
Map<String, double>? var152 = <String,double>{
  'mxL' : 0.5786021880683444,
  'gvO' : 0.49245480024270327,
  'gpo' : 0.35018747175114295,
  '8SeCHI' : 0.8209391464732114,
  'rclS-y' : 0.7009793584877041,
  '' : 0.8191692205522433
};
Map<String, int> var153 = <String,int>{
  '+t(g' : -2147483649
};
Map<String, int>? var154 = <String,int>{
  'm' : 31,
  '' : -86
};
Map<String, String> var155 = <String,String>{
  '9' : 'l9ZA',
  '@y\u2665pEWU' : '-9!&X',
  'Y8\u{1f600}c' : 'r\u{1f600}'
};
Map<String, String>? var156 = <String,String>{
  'y' : '',
  'H' : '\u2665N5+S',
  'wfv' : ')2BT',
  'Y#u8Qlq' : ''
};
MapEntry<bool, bool> var157 = MapEntry<bool, bool>(true, false);
MapEntry<bool, bool>? var158 = MapEntry<bool, bool>(true, true);
MapEntry<bool, double> var159 = MapEntry<bool, double>(false, 0.7189720368645013);
MapEntry<bool, double>? var160 = MapEntry<bool, double>(true, 0.05718290990501973);
MapEntry<bool, int> var161 = MapEntry<bool, int>(false, 10);
MapEntry<bool, int>? var162 = MapEntry<bool, int>(false, 42);
MapEntry<bool, String> var163 = MapEntry<bool, String>(true, 'XDT)#cz');
MapEntry<bool, String>? var164 = MapEntry<bool, String>(true, 'rs');
MapEntry<double, bool> var165 = MapEntry<double, bool>(0.6967688987067168, false);
MapEntry<double, bool>? var166 = new MapEntry<double, bool>(0.9273041760091207, true);
MapEntry<double, double> var167 = MapEntry<double, double>(0.4674260880636799, 0.2681781331022507);
MapEntry<double, double>? var168 = MapEntry<double, double>(0.5896994063346018, 0.11405923229960302);
MapEntry<double, int> var169 = MapEntry<double, int>(0.23980897080431207, 45);
MapEntry<double, int>? var170 = MapEntry<double, int>(0.0038614610909564195, 17);
MapEntry<double, String> var171 = MapEntry<double, String>(0.8372159925101335, 'PEq');
MapEntry<double, String>? var172 = MapEntry<double, String>(0.460306865449831, ') D0wrw');
MapEntry<int, bool> var173 = MapEntry<int, bool>(17, true);
MapEntry<int, bool>? var174 = MapEntry<int, bool>(31, true);
MapEntry<int, double> var175 = MapEntry<int, double>(38, 0.1687581975256468);
MapEntry<int, double>? var176 = MapEntry<int, double>(48, 0.5462937696243171);
MapEntry<int, int> var177 = MapEntry<int, int>(43, 24);
MapEntry<int, int>? var178 = MapEntry<int, int>(39, 11);
MapEntry<int, String> var179 = new MapEntry<int, String>(22, 'V\u2665\u{1f600}');
MapEntry<int, String>? var180 = MapEntry<int, String>(38, '-K\u2665lZ');
MapEntry<String, bool> var181 = new MapEntry<String, bool>('#', false);
MapEntry<String, bool>? var182 = MapEntry<String, bool>('n#-', true);
MapEntry<String, double> var183 = MapEntry<String, double>('w\u2665(', 0.472304272288969);
MapEntry<String, double>? var184 = new MapEntry<String, double>('))k', 0.7870788901211797);
MapEntry<String, int> var185 = MapEntry<String, int>('uXg', 37);
MapEntry<String, int>? var186 = new MapEntry<String, int>('\u2665z2R\u2665j', 5);
MapEntry<String, String> var187 = new MapEntry<String, String>('\u{1f600}0qw\u2665I', 'BnQr44');
MapEntry<String, String>? var188 = MapEntry<String, String>('xHkC', 'ex\u{1f600}@Cn1');

@pragma("vm:prefer-inline")
@pragma('RMR')
RangeError foo0(Null par1, int par2){
  if (par2 >= 40) {
    return var57;
  }  if ((Symbol('qLbDC') == var45)) {
    var163 = MapEntry<bool, String>(true, 'd@l');
    /// Single-line documentation comment.
    return (false ? IndexError.withLength(12, 3) : IndexError(33, 46, 'Ty', 'X', 35));
  } else {
    var69 = FormatException(')!(f5', 37, 23);
  }  return IndexError.withLength(11, 46);
}

@pragma("vm:prefer-inline")
Duration foo1(Set<String>? par1, MapEntry<bool, double> par2){
  /*
   * Multi-line
   * comment.
   */
  return Duration();
}

@pragma("vm:prefer-inline")
num? foo2(int par1){
  if (par1 >= 8) {
    return var79;
  }  print(MapEntry<double, bool>(0.5277731184035876, true));  return ((((Duration() >= var45) ? (!(var149[var139[var43]!]!)) : (!(var41))) ? ((var45 < Duration()) ? 23 : var75) : -51) ?? 0.1202309046951856);
}

extension fooE0 on Error {
  @pragma("vm:always-consider-inlining")
  double? foo0_Extension0(Map<int, String> par1, MapEntry<String, double> par2, int par3){
    if (par3 >= 4) {
      return var44;
    }    for (int loc0 = 0;loc0 < 36;loc0++){
      try {
        var118 ??= (var109[(Float32x4.wwxx as int)]! ? var118 : WeakReference<bool>(true));
        var101 = <bool>{var133[var25[(Float32x4.wyzw as int)]!]!, false, false};
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        throw WeakReference<double>(0.016660337187130336);
      } finally {
        var154 = <String,int>{
          ((var41 ? (((Duration() > var45) ? var99[var9[12]!]! : 'oM') + (var83 + var83)) : 'Krlar') * 23) : (Int32x4.zyyx as int),
          (((deprecated)).message) : loc0,
          ('obi\u26656' ?? ((var99[(var75++)]!).padRight(49, ''))) : (++var75),
          '' : -91
        };
      }
      break;

    }
    {
      int loc0 = 49;
      while (--loc0 > 0){
        switch ((((((Map<int, String>.unmodifiable((Map<int, String>.identity())))).isNotEmpty) ? (false ? (var41 ? true : (!(true))) : (var41 ? true : var41)) : var109[(Int32x4.zxxx as int)]!) ? var19[(var41 ? (var41 ? -27 : ((~((-(((~((loc0 ~/ var79))) | var21[-9007199254740992]!))))) << -5)) : (var75++))]! : (-((--var75))))){
          case 3604697027: {
            throw <bool,double>{
              ((((Int32x4.bool(false, false, false, false) ^ Int32x4.fromFloat32x4Bits(new Float32x4(0.7997379653852192, 0.08090611176627094, 0.7044848323552846, 0.6226926628953983)))).flagX) ? false : true) : 0.4650155768460633,
              var141[-52]! : 0.10443648659939486,
              var41 : (-((-((var93[loc0]! ? 0.12057746416804316 : 0.28771619943493665))))),
              ((StringBuffer(13)).isEmpty) : (cos((var41 ? 0.41297976799770963 : (true ? var143[(((false & true) ? true : true) ? loc0 : loc0)]! : 0.3744115117478435))) as double),
              true : (-((0.5375287584652763 ?? var135[(var109[4294967297]! ? 0.726199003541706 : var43)]!))),
              true : var127[true]!
            };
            break;
          }
          case 3604697032: {
            return 0.9177196189973402;
            break;
          }
          case 3604697037: {
            /// Single-line documentation comment.
            return 0.5978831885588192;
            break;
          }
        }
        print(ArgumentError.value(7, '', 28));
      }
    }    return 0.9181909838143959;
  }


}

extension fooE1 on MapEntry<String, double> {
  StateError? foo1_Extension0(MapEntry<double, int>? par1, WeakReference<String>? par2, MapEntry<int, bool>? par3, int par4){
    if (par4 >= 21) {
      return var64;
    }    print(((<int,String>{
      var13[var11[(~(var113[2147483647]!))]!]! : ((Deprecated('')).toString()),
      (Int32x4.xxxy as int) : ('wv' + (true ? ((IndexError.withLength(34, 16)).toString()) : 'o&#UU\u{1f600}')),
      (++var75) : (((var149[' YIwHi6']! ? var179 : MapEntry<int, String>(29, 'q\u2665B'))).toString()),
      (~(-31)) : 'kX',
      for (int loc0 in <int>{(0.7409910923298301 ~/ var79), (var75 ^ 26), -32, var75, (var41 ? (~((((bool.hasEnvironment('e')) ? (Int32x4.zwwy as int) : var11[6]!) >> 36))) : 9007199254740991)})
      (var21[(var93[28]! ? 6 : var137[0.5381492534886854]!)]! >> var15[var13[var75]!]!) : (var41 ? var83 : '3V\u26654@')
    }).isEmpty));
    print(<bool,bool>{
      (!((true ? (!(var109[var9[(var41 ? var75 : var153['\u{1f600}\u{1f600}q9j']!)]!]!)) : (true ? var125[false]! : var133[0.5813232108346785]!)))) : (var41 ? (!(var41)) : var149[var83]!)
    });    return (var41 ? StateError('\u{1f600}HVF') : ((((0.2554513769237188).isNegative) ? var41 : (var109[15]! ? true : var41)) ? (var109[(var75--)]! ?     fooE1(var183).foo1_Extension0(MapEntry<double, int>(0.5507633043950557, 7), var124, var174, par4 + 1) : StateError('\u2665j1P@')) : new StateError('njc51')));
  }

  Float32x4List? foo1_Extension1(Int32List? par1, int par2){
    if (par2 >= 3) {
      return Float32x4List(5);
    }    throw MapEntry<String, double>('HuJg', 0.9591969604260037);
  }

  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  MapEntry<bool, int> foo1_Extension2(Deprecated? par1){
    return var161;
  }


}

extension fooE2 on ByteData {
  @pragma("vm:prefer-inline")
  UnimplementedError? foo2_Extension0(MapEntry<double, double>? par1, Float32x4List? par2, Map<double, String>? par3, int par4){
    if (par4 >= 12) {
      return var62;
    }    return (var41 ? UnimplementedError('') : UnimplementedError('(r&#Xjg'));
  }

  @pragma("vm:never-inline")
  MapEntry<double, String> foo2_Extension1(Set<double> par1, String par2, ConcurrentModificationError par3){
    throw 0.6863435444085032;
  }


}

extension fooE3 on MapEntry<double, double> {
  @pragma("vm:entry-point")
@pragma('h5vElV5')
  Float64x2List foo3_Extension0(MapEntry<double, int>? par1, Set<bool> par2, int par3){
    if (par3 >= 22) {
      return ((Float64x2List(18)).sublist((Int32x4.xyxw as int), 9));
    }    var135.forEach((loc0, loc1){
      {
        int loc2 = 34;
        while (--loc2 > 0){
          {
            Map<String, double> loc3 = <String,double>{
              'Yt2)Ql' : 0.9367137922614464,
              'a#C' : 0.5707797243930806,
              '\u{1f600}z' : 0.17129965512339418,
              '\u{1f600}gpI1' : 0.46044798937427
            };
            {
              Map<int, String> loc4 = (Map<int, String>.of(<int,String>{
                if (true)                -35 : 'o8XDsR',
                2147483648 : 'zCs',
                -30 : 'FS7HsMk',
                -12 : '\u2665d&--',
                23 : '64',
                45 : 'bb'
              }));
              var82 ??= (false ? RegExp('j\u{1f600}NK&\u26652') : null);
              var29 = Int32x4List(27);
            }
          }
        }
      }
    });
    try {
      var130 = (((var89).isNotEmpty) ? <bool,int>{
        true : (-4294967296 >>> var13[var153['IqTX+']!]!),
        ((<int,String>{
          (++var75) : var83,
          -11 : 'T!',
          10 : var83
        }).isEmpty) : var9[var137[(0.06640483776530415 % var43)]!]!,
        false : ((var149[(base64Encode(new Uint8ClampedList(49)))]! ? 30 : (true ? 0 : var76)) ?? ((-74 > (-7 ?? 10)) ? 6 : (var79 ~/ 42))),
        false : var21[-4294967295]!
      } : ((!(true)) ? <bool,int>{
        (!(true)) : var9[var75]!,
        (false || (!((var41 ? false : true)))) : (-(var75)),
        (!(false)) : var75,
        ((RegExp('')).isCaseSensitive) : (++var75),
        (true ? (('YKH)\u2665').isEmpty) : ((('' * 34)).isEmpty)) : 6
      } : (var41 ? <bool,int>{
        true : (true ? (var41 ? (var75++) : var75) : var17[-3]!)
      } : <bool,int>{
        false : (24 ?? var19[(Float32x4.yxzx as int)]!),
        var109[4]! : var17[var75]!,
        var41 : -40,
        true : 17
      })));
      for (int loc0 = 0;loc0 < 42;loc0++){
        try {
          {
            int loc1 = 0;
            do {
              // Single-line comment.
              var157 = var157;
            } while (++loc1 < 23);
          }

          for (double loc1 in Float32List.fromList(Float32List(15))){
            {
              RangeError? loc2 = RangeError(11);
((var105).clear());
              var106 = ((var105).difference(<int>{14, (-((((true ? var76 : var76) ?? (~(21))) >> 1)))}));
            }
            var93 = var93;
          }
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          for (int loc1 = 0;loc1 < 4;loc1++){
            var28 = Float32x4List(29);
          }
          var137 = <double,int>{
            0.7000508415634014 : (var75--),
            0.9170234825108731 : (var75++)
          };
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      var40 = (true ? (deprecated) : Deprecated('2-+xV'));
      throw ArgumentError.notNull('KCqt');
    } finally {
      if ((bool.parse('\u2665 T'))) {
        var126 = var126;
        for (Float32x4 loc0 in (var141[(var75--)]! ? var27 : Float32x4List(8))){
          var130 = null;
          return var31;
        }
      } else {
        var127.forEach((loc0, loc1){
          var127 = <bool,double>{
            true : 0.21952646882558569,
            false : 0.8962792016985818,
            true : 0.6783186204307132
          };
        });
        var149 = <String,bool>{
          (Uri.encodeComponent(var83)) : (!((false ? false : var41))),
          (((((Duration() > Duration()) ? StringBuffer(22) : var89)).isNotEmpty) ? '97ayuix' : var83) : true,
          (ListBase.listToString(var5)) : (var45 >= (var125[(var133[var43]! | true)]! ? Duration() : (var41 ? ((var41 ? (Duration() + Duration()) : var45) * 27) :           foo1(var108, var159)))),
          ((var49).toString()) : false
        };
      }
    }    return     (var167).foo3_Extension0(MapEntry<double, int>(0.9264943042135568, 23), (false ? par2 : <bool>{var141[var129[false]!]!, (!((var41 ? false : false))), var149['-)w+g']!}), par3 + 1);
  }

  @pragma("vm:always-consider-inlining")
  @pragma("vm:entry-point")
  Map<double, int>? foo3_Extension1(Map<bool, String>? par1, List<bool> par2){
((StringBuffer(8)).writeCharCode((var75++)));    return ((var42 ?? (var149[' l&']! ? (false ? var41 : var141[var75]!) : ((((true ? var41 : var125[true]!) ? var111[29]! : var143[-17]!)).isNaN))) ? (((!((!(par2[var75]!)))) ? var125[((var79 >= (-(var75))) ? (false ? var93[-2147483648]! : ((0.2691367021626818).isFinite)) : (!((!((!((((var29[var11[var129[false]!]!]!).flagW) ?? false))))))))]! : (true ?? ((true ? var125[var41]! : (false ? false : (var109[-42]! ? false : false))) ? var125[(!(par2[-78]!))]! : (!(false))))) ? <double,int>{
      (-(0.7323563527120628)) : -66,
      0.03798017218144534 : 42
    } : var138) : ((var41 & false) ? ((var141[(var125[var41]! ? var75 : var75)]! ? (false ? false : false) : var41) ? <double,int>{
      var43 : (Float32x4.xxwx as int),
      0.5914364297839612 : 2147483649,
      0.599501795981045 : -34
    } : <double,int>{
      var135[(double.minPositive as double)]! : (Float32x4.yzxx as int),
      ((true ? var125[true]! : true) ? (-(0.9636782044937271)) : 0.3995556998914923) : var9[var13[var75]!]!
    }) : <double,int>{
      0.22780350107520164 : (var41 ? var9[37]! : var153['N']!),
      (false ? 0.9096837187588999 : 0.1264570435250184) : 33,
      (var23[(var75--)]! * var43) : var137[var43]!,
      0.2403993594817323 : -46
    }));
  }


}

extension fooE4 on double {
  @pragma("vm:always-consider-inlining")
@pragma('NI')
  Uint32List foo4_Extension0(){
    for (int loc0 = 0;loc0 < 8;loc0++){
(((Uint8List.fromList(Uint16List.fromList(Int16List(2))) + (var13 + Uint32List(21)))).insert((~(var5[loc0]!)), (var75--)));
      {
        int loc1 = 13;
        while (--loc1 > 0){
          var126 = <bool,bool>{
            (var133[0.775266776063443]! && ((((var41 ? 0.2264197757871088 : (exp(var23[(Int32x4.xzwy as int)]!) as double))).isFinite) ? (((-(0.4954856309293959))).isNegative) : true)) : ((-(0.11216306882627858)) < (var141[(++var75)]! ? var79 : (var43 % var43))),
            var41 : ((var42 ?? var42) ?? (true ? (var149['']! ? var93[loc1]! : false) : ((var151[var83]!).isInfinite))),
            false : true,
            (true ?? (!((!(false))))) : (false ? ((RegExp('rP')).isCaseSensitive) : (!(true))),
            (false ? ((var41 ? (!(var41)) : true) ? var149[var83]! : (var109[(false ? (++var75) : 38)]! ? false : false)) : var41) : ((RuneIterator(')7Iwnq')).moveNext())
          };
        }
      }
    }
    var63 = var63;    return var17;
  }


}

mixin class X0 {
  Error fld0_0 = Error();
  Float32x4List fld0_1 = Float32x4List(49);
  Map<double, double>? fld0_2 = <double,double>{
    0.9832153733869551 : 0.49211233121789544,
    0.9528047945528841 : 0.6375435856737025
  };
  Map<int, bool> fld0_3 = <int,bool>{
    -86 : false,
    8 : false,
    17 : true,
    -87 : true
  };

  MapEntry<double, double>? foo0_0(bool par1, Endian? par2){
    print(var9);    return MapEntry<double, double>(0.7047357887182424, 0.5560073367909757);
  }

  @pragma("vm:never-inline")
  Map<String, String>? foo0_1(int par1){
    if (par1 >= 26) {
      return <String,String>{
        '' : ((var149[(true ? (((var39).toString()) + var83) : ((Runes('5rkl+')).string))]! && var41) ? var155['']! : ((var93[par1]!).toString())),
        var131[(!((((Int32x4.fromFloat32x4Bits(Float32x4(0.42525259435041907, 0.9295227662185646, 0.08290528018287446, 0.028142990918302746))).flagW) ?? ((        foo1(var108, var159) * var75) <= var45))))]! : (Uri.decodeComponent(var83)),
        'Qrzs)\u2665e' : var83,
        var155['7QFd1']! : ((var125[(var41 ? var125[true]! : true)]! | (var41 || false)) ? var83 : ((((var147[(Int32x4.xzzy as int)]!).runes)).string)),
        ((-32 <= 0.7154750311071186) ? 'g' : (Uri.decodeFull(var155[var83]!))) : '4#Y'
      };
    }    var20 = (var41 ? Int64List.fromList(Int8List(14)) : var19);
    try {
      var75 ~/= var75;
      var3 = (var133[(-(0.22133172965838444))]! ? new ByteData(26) : ByteData(19));
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      return <String,String>{
        var83 : var115[(var41 ? -41 : var153[(true ? var83 : 'M4')]!)]!
      };
    }    return <String,String>{
      ((var73).toString()) : var83,
      'kl15Zxp' : var83,
      ((IntegerDivisionByZeroException()).toString()) : 'TjrE'
    };
  }

@override
  Int32x4List call(Error? par1, MapEntry<int, double> par2, int par3){
    {
      int loc0 = 12;
      while (--loc0 > 0){
        switch ((var75++)){
          case 413756676: {
            var59 = UnimplementedError('M');
            break;
          }
          case 413756685: {
            {
              int loc1 = 0;
              do {
                try {
                  try {
                    /*
                     * Multi-line
                     * comment.
                     */
                    switch (((var41 ? (var75 ^ (~(par3))) : var5[(Float32x4.wzwy as int)]!) ^ (-27 >> ((Float32x4.zwyx as int) & var21[var19[32]!]!)))){
                      case 220802985: {
                        var98 = ((var149[(((var39).toString()) + (ListBase.listToString(var21)))]! ? var125[var41]! : ((var109[(~(-38))]! | ((0.6884337548812406).isFinite)) ? ((bool.fromEnvironment(((false ^ var133[0.4459882199724323]!) ? 'F' : var131[var141[26]!]!))) ? var41 : (((('PBzpA)e').toLowerCase())).endsWith(('oszCQ' + '!\u2665L')))) : var125[var41]!)) ? Uint8List.fromList(Uint32List.fromList(Uint8ClampedList.fromList(Uint64List.fromList(Uint8ClampedList(42))))) : Uint8ClampedList.fromList(Int64List(21)));
                        break;
                      }
                      case 220802990: {
                        var157 = new MapEntry<bool, bool>(false, true);
                        break;
                      }
                      default: {
                        var169 = MapEntry<double, int>(0.9059354289989747, 21);
                        break;
                      }
                    }
                  } on OutOfMemoryError {
                    oom();
                  } on StackOverflowError {
                    oom();
                  } catch (exception, stackTrace) {
                    var129 = <bool,int>{
                      (true ? false : (var42 ?? (                      foo1(<String>{'HgMw'}, var159) > Duration()))) : var137[((!(var133[(var151[(false ? 'hjE0+' : 'nIe4')]! * var79)]!)) ? (-(0.8134516569284468)) : (0.5356460972684447 + (var43 - 0.9263106082125804)))]!,
                      var41 : (++par3)
                    };
                  }
                  try {
                    var104 = null;
                  } on OutOfMemoryError {
                    oom();
                  } on StackOverflowError {
                    oom();
                  } catch (exception, stackTrace) {
                    var84 = var115[var113[(false ? loc1 : 32)]!]!;
                  } finally {
                    var25 = var25;
                  }
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  var87 = RuneIterator.at('', 11);
                }
              } while (++loc1 < 19);
            }

            break;
          }
          case 413756694: {
            {
              List<bool> loc1 = var93;
              var17[(Float32x4.xwzx as int)] = (++par3);
            }
            break;
          }
        }
        {
          int loc1 = 13;
          while (--loc1 > 0){
            var75 >>>= (Int32x4.zxxx as int);
          }
        }
      }
    }    return ((var29).sublist(((false ? (var75 << 0) : var153[var83]!) << (par3 ^ 20)), var76));
  }

  void run() {
    var171 = MapEntry<double, String>(0.9381628503559789, 'l');
    print(((!((bool.fromEnvironment('Rq')))) ? var49 : var49));
  }
}

extension XE0 on X0 {
  @pragma("vm:prefer-inline")
  Int32List? foo0_Extension0(int par1){
    if (par1 >= 3) {
      return var16;
    }    return Int32List(35);
  }

@pragma('')
  Uint64List? foo0_Extension1(Expando<double> par1, Float64x2List par2) => var22;


}

class X1 extends X0 {
  Map<int, double>? fld1_0 = <int,double>{
    -58 : 0.7941748631503647
  };

  @pragma("vm:entry-point")
  MapEntry<bool, bool>? foo1_0(Map<bool, double> par1, Uint16List? par2, int par3){
    if (par3 >= 9) {
      return var158;
    }    try {
      if (((var43).isInfinite)) {
        /**
         ** Multi-line
         ** documentation comment.
         */
        print(<String>[var83, ('' + 'gTC\u{1f600}Y\u{1f600}d'), ('!9\u2665D#Yj' * 44)]);
      } else {
        for (int loc0 = 0;loc0 < 45;loc0++){
          var116 = Expando<String>('');
        }
        var64 = StateError('J\u{1f600}\u2665');
      }
      if (((var93 + <bool>[((var46 ?? new Duration()) < var45)]) == UnimplementedError('\u2665hAV'))) {
        var57 = var57;
        for (int loc0 = 0;loc0 < 48;loc0++){
          var104 = <double>{0.8083566869682375, 0.7097499166731565, (true ? ((-((((var151['']!).abs() as double) + loc0))) - (-((var43 % var43)))) : (-(var95[var145[(Float32x4.wwxy as int)]!]!))), (-(((var41 ? (false ? 0.7388240872039685 : ((0.41884073775840547).sign as double)) :           fooE0(var49).foo0_Extension0((Map<int, String>.from(<int,String>{
            var15[loc0]! : var83
          })), MapEntry<String, double>('', 0.6382036781283399), 0)) ?? ((loc0 == var133) ? var43 : (-((var44 ?? ((0.031136615830604897).truncateToDouble() as double)))))))), 0.44824513430863566, (-((false ? (loc0 / var79) : (var41 ? 0.1808634816126512 : 0.5430700618442325)))), var43};
          var173 = MapEntry<int, bool>(41, true);
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      var151.forEach((loc0, loc1){
        {
          StackOverflowError loc2 = new StackOverflowError();
          /// Single-line documentation comment.
          for (int loc3 in Uint64List(15)){
            var44 ??= (            var67.foo0_Extension0(<int,String>{
              -25 : 'O',
              -5 : 'Ouq',
              3 : ''
            }, var183, 0) ?? (((((true ? RegExp('\u2665Y') : RegExp('o4xO'))).isUnicode) ? var75 : 4) / (-(0.5994119224351754))));
            var7 = Uint8List(13);
          }
        }
      });
      /*
       * Multi-line
       * comment.
       */
      var32 = ((      (var167).foo3_Extension0(var170, <bool>{true, true}, 0)).sublist((var75++), -2147483648));
    }
    for (double loc0 in var95){
      {
        int loc1 = 0;
        do {
          var101 = <bool>{var93[(++var75)]!, false};
        } while (++loc1 < 35);
      }

      {
        Endian loc1 = (Endian.big);
        /*
         * Multi-line
         * comment.
         */
        switch (var75){
          case 2026838557: {
            var114 ??= Expando<int>('jotLn');
            break;
          }
          case 2026838560: {
            var155 = <String,String>{
              'xPUfxu9' : var83,
              (<String,String>{
                ((((!(true)) ? FormatException('e\u2665k4ez', 18, 5) : FormatException('-g\u{1f600}Q\u{1f600}', 36, 43))).message) : var99[var11[var75]!]!,
                '\u2665M' : ((true ? var93[var75]! : false) ? (var83 + var131[var109[33]!]!) : var147[(var75++)]!),
                var83 : var139[loc0]!,
                ((((var141[(-((Int32x4.wxyz as int)))]! ? Duration() : (Duration() ?? Duration())) ?? var45) <= Duration()) ? (var41 ? (true ? var83 : var83) : '') : var83) : var131[(!(false))]!,
                ((RegExp('nyPz\u{1f600}K')).pattern) : var147[(true ? 27 : var75)]!,
                (var41 ? '' : var99[(-((var76 ?? var145[var17[-31]!]!)))]!) : 'MP#',
                'k!Ikr' : ''
              }[((0.6281645211986575).toString())]! * 26) : var83,
              (String.fromCharCode((~((-((~(0)))))))) : <String,String>{
                'uof' : 'r\u2665',
                (((RegExp('RCkAH R')).isDotAll) ? 'u\u{1f600}rlhz' : (Uri.encodeFull('w'))) : '6-WER'
              }[((var73).toString())]!,
              var115[(var141[-19]! ? (-((~((Int32x4.xxzy as int))))) : (Float32x4.wwzy as int))]! : ((FormatException('u\u2665', 36, 35)).toString()),
              <String,String>{
                (false ? (var149[var115[var9[var145[9007199254740992]!]!]!]! ? 'K+x' : var83) : '\u2665Q') : var99[(Int32x4.xzwy as int)]!
              }['mF']! : ((var42 ?? var41) ? ((var41 ? (!(false)) : var141[-65]!) ? var131[(bool.fromEnvironment(var83))]! : '') : ((!(true)) ? ((FormatException('89i\u{1f600}8E', 44, 27)).toString()) : var83)),
              var83 : (var83 + (String.fromEnvironment(var83)))
            };
            break;
          }
          default: {
            {
              Uint16List? loc2 = Uint16List(21);
              /// Single-line documentation comment.
              var24 = Float32List(5);
              var117 = (var41 ? WeakReference<bool>(false) : var117);
            }
            break;
          }
        }
        var73 = ((((!(var41)) & var41) || true) ? var73 : IntegerDivisionByZeroException());
      }
    }    return MapEntry<bool, bool>(true, true);
  }

@override
  @pragma("vm:always-consider-inlining")
  Int32x4List call(Error? par1, MapEntry<int, double> par2, int par3){
    {
      StringBuffer loc0 = var89;
      {
        int loc1 = 0;
        do {
          for (int loc2 = 0;loc2 < 39;loc2++){
            throw (var41 ? <String,bool>{
              ('\u{1f600}\u2665r\u{1f600}e' * 48) : true,
              't' : (var149['U8GGX']! ? (var42 ?? var41) : (!((!(var41))))),
              (String.fromCharCode(39)) : (var125[(var93[var19[12]!]! | var149[var115[var75]!]!)]! ? (var99 == var17) : (var149[var147[(var75 ~/ -82)]!]! && ((var81).isDotAll))),
              var147[var129[((var125[((!((!(var41)))) | var41)]! ? true : false) ? false : (((var133[var43]! ? RuneIterator.at('', 47) : var87)).moveNext()))]!]! : var93[((IndexError(14, 33, 'dC', 'V\u2665', 42)).start as int)]!
            } : var149);
          }
          var25 = (true ? Float64List.fromList(Float32List.fromList(Float32List.fromList(Float64List.fromList(<double>[0.5815632480874388])))) : var25);
        } while (++loc1 < 49);
      }

    }    return new Int32x4List(25);
  }

  void run() {
    super.run();
    for (int loc0 = 0;loc0 < 24;loc0++){
((((<int>{-15, 0, -32, -8}).intersection(<int>{2}))).clear());
      var151.forEach((loc1, loc2){
        for (bool loc3 in <bool>[true, false, true, false]){
          {
            int loc4 = 23;
            while (--loc4 > 0){
              var149['t7'] = true;
            }
          }
        }
        var149 = <String,bool>{
          'FD\u{1f600}\u{1f600}' : false,
          'Yy\u2665eK!' : true,
          '#' : false
        };
      });
    }
    try {
      try {
        return;

      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        var49 = AssertionError(42);
      } finally {
        var11 = var11;
        for (int loc0 = 0;loc0 < 37;loc0++){
          {
            ConcurrentModificationError loc1 = ConcurrentModificationError(9);
            var72 = var71;
          }
        }
      }
      switch (var75){
        case 3386784489: {
          var183 = MapEntry<String, double>('U)uWK', 0.5205217191537349);
          break;
        }
        case 3386784494: {
          var181 = MapEntry<String, bool>('', false);
          break;
        }
        default: {
          for (double loc0 in var25){
            break;

          }
          break;
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      for (double loc0 in Float64List.fromList(Float64List.fromList(Float64List(45)))){
        var118 ??= WeakReference<bool>(true);
        var56 = var55;
      }
      var143 = <int,double>{
        22 : 0.601877131022102,
        -93 : 0.19173812815652003,
        -10 : 0.4226271399246698,
        6442450944 : 0.14174409169348612,
        9007199254740992 : 0.8778840081785132,
        -39 : 0.6944710348772238,
        -52 : 0.8071941681750633
      };
    }
  }
}

extension XE1 on X1 {
  Uint16List foo1_Extension0(){
    switch ((var75--)){
      case 2935382676: {
        /*
         * Multi-line
         * comment.
         */
        for (int loc0 in Int16List.fromList(Uint32List(46))){
          /// Single-line documentation comment.
          var134 = <double,bool>{
            0.8989897222720287 : (!(true)),
            0.3729846745324955 : ((!((17 > -89))) ? ((Duration() > var45) | (((Uri.decodeComponent('GR5On')) == ArgumentError.value(46, 'uS\u{1f600}G', 48)) ? ((var41 ? false : var109[var75]!) && true) : var125[((-97).isOdd)]!)) : false),
            ((0.2790229371463483).remainder(var25[(~(var15[15]!))]!) as double) : ((((-(0.6404855913437948)) - var79)).isNaN),
            (sin((0.4722337543011126 + 0.9615944363613725)) as double) : (!((var41 ? false : var41))),
            var127[((var75).isEven)]! : false
          };
        }
        break;
      }
      case 2935382686: {
        for (int loc0 in var15){
          var178 = MapEntry<int, int>(19, 46);
          for (int loc1 = 0;loc1 < 40;loc1++){
            var64 ??=             var183.foo1_Extension0(MapEntry<double, int>(0.19803859284097647, 23), WeakReference<String>('1qp'), var174, 0);
          }
        }
        break;
      }
      default: {
        /*
         * Multi-line
         * comment.
         */
        var143.forEach((loc0, loc1){
          if (true) {
            var88 = RuneIterator.at('-', 1);
            {
              int loc2 = 0;
              do {
                /**
                 ** Multi-line
                 ** documentation comment.
                 */
                var106 = <int>{5, 2147483647, -5,                 for (int loc3 in <int>[                for (int loc4 in <int>{39, -54, 4294967296, 34, -29})
22,                 for (int loc4 in <int>[49, -16, 33, -86, -7])
17, -25])
4294967296, 13, -55, -95};
                var139 = var139;
              } while (++loc2 < 26);
            }

          } else {
            var12 = var12;
          }
        });
        break;
      }
    }    return Uint16List.fromList(Int32List.fromList(new Uint8ClampedList(4)));
  }


}

class X2 with X0 {
  List<int>? fld2_0 = Int32List.fromList(Int8List(10));

  @pragma("vm:prefer-inline")
@pragma('L( ')
  MapEntry<double, double>? foo0_0(bool par1, Endian? par2){
    throw (par1 ? <bool,bool>{
      (!(var93[31]!)) : (var133[(-(((var111[11]!).truncateToDouble() as double)))]! ? true : var125[false]!),
      ((RuneIterator('n 2P')).moveNext()) : (false ? ((-10).isEven) : ((!(true)) ? (par1 ? (var93[(-(var75))]! ? true : (par1 ? var41 : true)) : true) : false)),
      (!(((Duration() >= var45) ^ false))) : (var45 < Duration()),
      (true ? par1 : (true ? (!(false)) : var93[(Float32x4.xyyw as int)]!)) : true
    } : <bool,bool>{
      ((var147).isEmpty) : var41,
      (par1 ? fld0_3[(true ? var5[29]! : 49)]! : var41) : true,
      var141[((false | false) ? var19[(true ? var75 : (Float32x4.yzxy as int))]! : 19)]! : var125[(par1 ? var149[var131[(!(((var81).isUnicode)))]!]! : par1)]!,
      (((('IyoxAk').isNotEmpty) ^ (par1 ? false : var41)) || false) : (((((0.6038579402595939).ceilToDouble() as double)).isNegative) ? true : var41),
      var41 : (true ? true : par1)
    });
  }

  @pragma("vm:entry-point")
  MapEntry<double, int> foo2_0(ConcurrentModificationError par1, String par2, Duration par3){
    /*
     * Multi-line
     * comment.
     */
    {
      int loc0 = 0;
      do {
        {
          FormatException? loc1 = FormatException('q', 21, 33);
          throw MapEntry<bool, String>(false, 'zS@Mr\u2665U');
        }
      } while (++loc0 < 16);
    }
    return var169;
  }

  @pragma("vm:always-consider-inlining")
  double foo2_1(num? par1, MapEntry<double, int> par2, MapEntry<bool, double> par3){
    for (double loc0 in var23){
      print(var12);
      print('rw');
    }    return (-((var149['FEr ']! ? 0.550520266705619 : 0.7450300106936567)));
  }

@override
@pragma('9(')
  Int32x4List call(Error? par1, MapEntry<int, double> par2, int par3){
    if (par3 >= 28) {
      return var29;
    }    var186 ??= MapEntry<String, int>('4W', 13);    return     X2()(UnsupportedError('uR&\u2665j'), MapEntry<int, double>(9, 0.4750317499283103), par3 + 1);
  }

  void run() {
    super.run();
    {
      String? loc0 = (var84 ?? '\u2665wG+N(');
      var127 = var127;
((Int8List(14)).fillRange(-37, (Float32x4.yxwz as int), 32));
    }
    try {
      print(var119);
      if (false) {
        /// Single-line documentation comment.
        switch (var75){
          case 2354141843: {
            switch ((Int32x4.wywx as int)){
              case 3448112187: {
                try {
                  var121 = WeakReference<int>(18);
                  if (false) {
                    var149[var83] = ((!(var41)) && true);
                    var3 = ByteData(23);
                  } else {
                    var126 = (((((!((!(false)))) ? (true ? (-(var25[-88]!)) :                     foo2_1((0.41865796374857256 ?? 0.9493365112753583), MapEntry<double, int>(0.277418833305056, 24), MapEntry<bool, double>(false, 0.9210939152799726))) : var43)).isNaN) ? <bool,bool>{
                      true : false
                    } : <bool,bool>{
                      false : true,
                      true : true,
                      true : false
                    });
                    switch ((((var41 ? true : (!(false))) ? 41 : var153['wAnNHpA']!) & (var75--))){
                      case 1138435278: {
                        var16 = (Int32List.fromList(Uint32List.fromList(Uint8ClampedList(45))));
                        break;
                      }
                      case 1138435287: {
                        /*
                         * Multi-line
                         * comment.
                         */
                        var2 = var1;
                        break;
                      }
                      case 1138435296: {
                        var107 = (false ? var107 : ((((var89).isNotEmpty) & (13 <= 7)) ? <String>{'SJGB', ' KS\u2665x+'} : <String>{'ZQq\u2665)P', 'Bj\u2665s', 'wV+e', 'VA+', 'twNw', ''}));
                        break;
                      }
                    }
                  }
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  var27[((true ? var76 : var76) ?? (var75++))] -= ((((-((-(Float32x4.fromFloat64x2(Float64x2.splat(0.971167260509278))))))).min((Float32x4.fromFloat64x2(Float64x2.zero()) - (((var33 + (-(Float32x4(0.7174876249470318, 0.5091326566921542, 0.6030848184372289, 0.2240987854192834))))).max(Float32x4.fromFloat64x2(Float64x2(0.6084154142466716, 0.09296852499584218))))))) ?? var33);
                }
                break;
              }
              case 3448112190: {
                return;

                break;
              }
              default: {
                var55 = IndexError.withLength(13, 36);
                break;
              }
            }
            break;
          }
          case 2354141852: {
            var7 = new Uint8List(29);
            break;
          }
          default: {
            /**
             ** Multi-line
             ** documentation comment.
             */
            {
              UnsupportedError? loc0 = IntegerDivisionByZeroException();
              var96 = null;
              print(<bool,double>{
                true : 0.537080005717073,
                true : 0.8214738592072651
              });
            }
            break;
          }
        }
        {
          int loc0 = 0;
          do {
            var111 = (false ? var111 : Expando<double>(')LPpnO1'));
          } while (++loc0 < 47);
        }

      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      /// Single-line documentation comment.
      var155.forEach((loc0, loc1){
        try {
          var147 = var147;
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var132 = <bool,String>{
            false : 'MNMCe',
            true : 'Ym\u{1f600}L\u{1f600}'
          };
        } finally {
          for (int loc2 = 0;loc2 < 25;loc2++){
            var85 = Runes('K8#&');
          }
        }
        loc1 = ((false ? '@y\u2665qx' : var84) ?? 'og84');
      });
      throw var23;
    } finally {
      return;

    }
  }
}

extension XE2 on X2 {
  Uint32List foo2_Extension0(){
    return (Uint32List.fromList(Int16List.fromList(Int32List(47))));
  }

  @pragma("vm:prefer-inline")
  Map<String, String>? foo2_Extension1(MapEntry<String, String>? par1, MapEntry<String, String>? par2, int par3){
    if (par3 >= 35) {
      return <String,String>{
        var139[0.5144395943404294]! : (var109[-97]! ? var83 : ('As' + 'q')),
        '' : (var133[0.08298954772266443]! ? 'Z+xjv@8' : 'iE'),
        'IB' : var83,
        (var139[0.9042711456388836]! * 3) : (('9uhy').trim()),
        'wV' : (var84 ?? 'pjC')
      };
    }    var106 = <int>{(-((~((--var75))))), ((!((bool.parse(var83)))) ? (--var75) : (--var75)), var75, (-((-(((false ? (Int32x4.wyxy as int) : -14) ?? (var75 >>> (-88 ?? var75))))))),     for (int loc0 in <int>[(Int32x4.xwyz as int)])
loc0};
    {
      int loc0 = 35;
      while (--loc0 > 0){
        throw var91;
      }
    }    return     foo2_Extension1(MapEntry<String, String>('Oe', 'k'), par2, par3 + 1);
  }

  @pragma("vm:always-consider-inlining")
  @pragma("vm:prefer-inline")
  MapEntry<int, String> foo2_Extension2(Map<bool, int> par1, Expando<bool> par2, Map<int, double> par3) => var179;


}

main() {
  try {
    foo0(null, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1(((var133[var43]! ? (!(true)) : false) ? <String>{')rhxQ'} : var108), MapEntry<bool, double>(true, 0.7219711538265348));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    foo2(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo2() throws');
  }
  try {
    fooE0(var57).foo0_Extension0(<int,String>{
      2147483647 : 'AYKR',
      -36 : 'Q',
      30 : 'X9GjAJL',
      -65 : ''
    }, MapEntry<String, double>('\u2665r', 0.5534391899492125), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var57).foo0_Extension0() throws');
  }
  try {
    var183.foo1_Extension0(MapEntry<double, int>(0.1894936607873835, 39), WeakReference<String>('aJ'), MapEntry<int, bool>(49, false), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var183.foo1_Extension0() throws');
  }
  try {
    fooE1(var183).foo1_Extension1((Int32List.fromList((List<int>.filled(26, -4294967296)))), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE1(var183).foo1_Extension1() throws');
  }
  try {
    fooE1(var183).foo1_Extension2(Deprecated('mZ\u{1f600}2+h4'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE1(var183).foo1_Extension2() throws');
  }
  try {
    var3.foo2_Extension0(MapEntry<double, double>(0.207356559787513, 0.11833223464241671), (var125[var41]! ? Float32x4List(34) : Float32x4List(1)), var140, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var3.foo2_Extension0() throws');
  }
  try {
    fooE2(var3).foo2_Extension1(var103, var99[var75]!, ConcurrentModificationError(27));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE2(var3).foo2_Extension1() throws');
  }
  try {
    var167.foo3_Extension0(MapEntry<double, int>(0.9460756281207867, 23), <bool>{true, false}, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var167.foo3_Extension0() throws');
  }
  try {
    (var167).foo3_Extension1(<bool,String>{
      false : 'e@iy32\u{1f600}',
      false : '',
      true : 'F(2D',
      false : ' z-sH\u{1f600}&',
      true : 'SE'
    }, var93);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var167).foo3_Extension1() throws');
  }
  try {
    fooE4(var43).foo4_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var43).foo4_Extension0() throws');
  }

  try {
    X0().foo0_0(((var147).isEmpty), (Endian.big));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0().foo0_1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_1 throws');
  }
  try {
    X0()(StackOverflowError(), (false ? MapEntry<int, double>(8, 0.22390327669800447) : var175), (var75--));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    XE0(X0()).foo0_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE0(X0()).foo0_Extension0 throws');
  }
  try {
    XE0(X0()).foo0_Extension1(Expando<double>(' IZy\u{1f600}6c'), Float64x2List(47));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE0(X0()).foo0_Extension1 throws');
  }
  try {
    X1().foo1_0(var127, (Uint16List.fromList((Uri.parseIPv4Address('')))), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_0 throws');
  }
  try {
    X1()((true ? StackOverflowError() : var61), MapEntry<int, double>(43, 0.5681880589403526), ((((0.845123436472903 ?? (true ? var25[var113[(Float32x4.wzww as int)]!]! : 0.11144470530193629))).isNegative) ? (Float32x4.yzwy as int) : (var75 ^ (true ? -9 : var17[44]!))));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    X1().foo1_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension0 throws');
  }
  try {
    X2().foo2_0(var65, ('f\u2665' + ''), Duration());
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_0 throws');
  }
  try {
    X2().foo2_1(-26, MapEntry<double, int>(0.20916791885319086, 3), new MapEntry<bool, double>(true, 0.05962754290288752));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_1 throws');
  }
  try {
    X2()(((!(true)) ? var63 : (((StringBuffer(36)).isNotEmpty) ? ConcurrentModificationError(46) : UnimplementedError(''))), MapEntry<int, double>(29, 0.8757019404652541), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2() throws');
  }
  try {
    XE2(X2()).foo2_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE2(X2()).foo2_Extension0 throws');
  }
  try {
    X2().foo2_Extension1(MapEntry<String, String>('@K-Gv', 'Z0FR'), MapEntry<String, String>('Ps', 'KC'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_Extension1 throws');
  }
  try {
    XE2(X2()).foo2_Extension2(<bool,int>{
      true : 3,
      true : -2147483648
    }, var109, var143);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE2(X2()).foo2_Extension2 throws');
  }
  try {
    X0().foo0_0((false ? var93[(Float32x4.wyxw as int)]! : true), (Endian.big));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X2().run();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().run() throws');
  }
  try {
    print('var0: $var0');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var0 throws');
  }
  try {
    print('var1: $var1');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var1 throws');
  }
  try {
    print('var2: $var2');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var2 throws');
  }
  try {
    print('var3: $var3');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var3 throws');
  }
  try {
    print('var4: $var4');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var4 throws');
  }
  try {
    print('var5: $var5');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var5 throws');
  }
  try {
    print('var6: $var6');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var6 throws');
  }
  try {
    print('var7: $var7');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var7 throws');
  }
  try {
    print('var8: $var8');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var8 throws');
  }
  try {
    print('var9: $var9');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var9 throws');
  }
  try {
    print('var10: $var10');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var10 throws');
  }
  try {
    print('var11: $var11');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var11 throws');
  }
  try {
    print('var12: $var12');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var12 throws');
  }
  try {
    print('var13: $var13');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var13 throws');
  }
  try {
    print('var14: $var14');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var14 throws');
  }
  try {
    print('var15: $var15');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var15 throws');
  }
  try {
    print('var16: $var16');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var16 throws');
  }
  try {
    print('var17: $var17');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var17 throws');
  }
  try {
    print('var18: $var18');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var18 throws');
  }
  try {
    print('var19: $var19');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var19 throws');
  }
  try {
    print('var20: $var20');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var20 throws');
  }
  try {
    print('var21: $var21');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var21 throws');
  }
  try {
    print('var22: $var22');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var22 throws');
  }
  try {
    print('var23: $var23');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var23 throws');
  }
  try {
    print('var24: $var24');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var24 throws');
  }
  try {
    print('var25: $var25');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var25 throws');
  }
  try {
    print('var26: $var26');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var26 throws');
  }
  try {
    print('var27: $var27');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var27 throws');
  }
  try {
    print('var28: $var28');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var28 throws');
  }
  try {
    print('var29: $var29');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var29 throws');
  }
  try {
    print('var30: $var30');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var30 throws');
  }
  try {
    print('var31: $var31');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var31 throws');
  }
  try {
    print('var32: $var32');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var32 throws');
  }
  try {
    print('var33: $var33');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var33 throws');
  }
  try {
    print('var34: $var34');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var34 throws');
  }
  try {
    print('var35: $var35');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var35 throws');
  }
  try {
    print('var36: $var36');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var36 throws');
  }
  try {
    print('var37: $var37');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var37 throws');
  }
  try {
    print('var38: $var38');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var38 throws');
  }
  try {
    print('var39: $var39');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var39 throws');
  }
  try {
    print('var40: $var40');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var40 throws');
  }
  try {
    print('var41: $var41');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var41 throws');
  }
  try {
    print('var42: $var42');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var42 throws');
  }
  try {
    print('var43: $var43');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var43 throws');
  }
  try {
    print('var44: $var44');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var44 throws');
  }
  try {
    print('var45: $var45');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var45 throws');
  }
  try {
    print('var46: $var46');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var46 throws');
  }
  try {
    print('var47: $var47');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var47 throws');
  }
  try {
    print('var48: $var48');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var48 throws');
  }
  try {
    print('var49: $var49');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var49 throws');
  }
  try {
    print('var50: $var50');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var50 throws');
  }
  try {
    print('var51: $var51');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var51 throws');
  }
  try {
    print('var52: $var52');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var52 throws');
  }
  try {
    print('var53: $var53');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var53 throws');
  }
  try {
    print('var54: $var54');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var54 throws');
  }
  try {
    print('var55: $var55');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var55 throws');
  }
  try {
    print('var56: $var56');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var56 throws');
  }
  try {
    print('var57: $var57');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var57 throws');
  }
  try {
    print('var58: $var58');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var58 throws');
  }
  try {
    print('var59: $var59');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var59 throws');
  }
  try {
    print('var60: $var60');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var60 throws');
  }
  try {
    print('var61: $var61');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var61 throws');
  }
  try {
    print('var62: $var62');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var62 throws');
  }
  try {
    print('var63: $var63');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var63 throws');
  }
  try {
    print('var64: $var64');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var64 throws');
  }
  try {
    print('var65: $var65');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var65 throws');
  }
  try {
    print('var66: $var66');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var66 throws');
  }
  try {
    print('var67: $var67');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var67 throws');
  }
  try {
    print('var68: $var68');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var68 throws');
  }
  try {
    print('var69: $var69');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var69 throws');
  }
  try {
    print('var70: $var70');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var70 throws');
  }
  try {
    print('var71: $var71');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var71 throws');
  }
  try {
    print('var72: $var72');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var72 throws');
  }
  try {
    print('var73: $var73');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var73 throws');
  }
  try {
    print('var74: $var74');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var74 throws');
  }
  try {
    print('var75: $var75');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var75 throws');
  }
  try {
    print('var76: $var76');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var76 throws');
  }
  try {
    print('var77: $var77');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var77 throws');
  }
  try {
    print('var78: $var78');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var78 throws');
  }
  try {
    print('var79: $var79');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var79 throws');
  }
  try {
    print('var80: $var80');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var80 throws');
  }
  try {
    print('var81: $var81');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var81 throws');
  }
  try {
    print('var82: $var82');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var82 throws');
  }
  try {
    print('var83: $var83');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var83 throws');
  }
  try {
    print('var84: $var84');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var84 throws');
  }
  try {
    print('var85: $var85');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var85 throws');
  }
  try {
    print('var86: $var86');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var86 throws');
  }
  try {
    print('var87: $var87');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var87 throws');
  }
  try {
    print('var88: $var88');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var88 throws');
  }
  try {
    print('var89: $var89');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var89 throws');
  }
  try {
    print('var90: $var90');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var90 throws');
  }
  try {
    print('var91: $var91');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var91 throws');
  }
  try {
    print('var92: $var92');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var92 throws');
  }
  try {
    print('var93: $var93');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var93 throws');
  }
  try {
    print('var94: $var94');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var94 throws');
  }
  try {
    print('var95: $var95');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var95 throws');
  }
  try {
    print('var96: $var96');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var96 throws');
  }
  try {
    print('var97: $var97');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var97 throws');
  }
  try {
    print('var98: $var98');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var98 throws');
  }
  try {
    print('var99: $var99');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var99 throws');
  }
  try {
    print('var100: $var100');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var100 throws');
  }
  try {
    print('var101: $var101');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var101 throws');
  }
  try {
    print('var102: $var102');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var102 throws');
  }
  try {
    print('var103: $var103');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var103 throws');
  }
  try {
    print('var104: $var104');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var104 throws');
  }
  try {
    print('var105: $var105');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var105 throws');
  }
  try {
    print('var106: $var106');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var106 throws');
  }
  try {
    print('var107: $var107');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var107 throws');
  }
  try {
    print('var108: $var108');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var108 throws');
  }
  try {
    print('var109: $var109');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var109 throws');
  }
  try {
    print('var110: $var110');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var110 throws');
  }
  try {
    print('var111: $var111');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var111 throws');
  }
  try {
    print('var112: $var112');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var112 throws');
  }
  try {
    print('var113: $var113');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var113 throws');
  }
  try {
    print('var114: $var114');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var114 throws');
  }
  try {
    print('var115: $var115');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var115 throws');
  }
  try {
    print('var116: $var116');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var116 throws');
  }
  try {
    print('var117: $var117');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var117 throws');
  }
  try {
    print('var118: $var118');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var118 throws');
  }
  try {
    print('var119: $var119');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var119 throws');
  }
  try {
    print('var120: $var120');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var120 throws');
  }
  try {
    print('var121: $var121');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var121 throws');
  }
  try {
    print('var122: $var122');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var122 throws');
  }
  try {
    print('var123: $var123');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var123 throws');
  }
  try {
    print('var124: $var124');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var124 throws');
  }
  try {
    print('var125: $var125');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var125 throws');
  }
  try {
    print('var126: $var126');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var126 throws');
  }
  try {
    print('var127: $var127');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var127 throws');
  }
  try {
    print('var128: $var128');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var128 throws');
  }
  try {
    print('var129: $var129');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var129 throws');
  }
  try {
    print('var130: $var130');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var130 throws');
  }
  try {
    print('var131: $var131');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var131 throws');
  }
  try {
    print('var132: $var132');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var132 throws');
  }
  try {
    print('var133: $var133');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var133 throws');
  }
  try {
    print('var134: $var134');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var134 throws');
  }
  try {
    print('var135: $var135');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var135 throws');
  }
  try {
    print('var136: $var136');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var136 throws');
  }
  try {
    print('var137: $var137');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var137 throws');
  }
  try {
    print('var138: $var138');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var138 throws');
  }
  try {
    print('var139: $var139');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var139 throws');
  }
  try {
    print('var140: $var140');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var140 throws');
  }
  try {
    print('var141: $var141');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var141 throws');
  }
  try {
    print('var142: $var142');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var142 throws');
  }
  try {
    print('var143: $var143');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var143 throws');
  }
  try {
    print('var144: $var144');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var144 throws');
  }
  try {
    print('var145: $var145');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var145 throws');
  }
  try {
    print('var146: $var146');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var146 throws');
  }
  try {
    print('var147: $var147');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var147 throws');
  }
  try {
    print('var148: $var148');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var148 throws');
  }
  try {
    print('var149: $var149');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var149 throws');
  }
  try {
    print('var150: $var150');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var150 throws');
  }
  try {
    print('var151: $var151');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var151 throws');
  }
  try {
    print('var152: $var152');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var152 throws');
  }
  try {
    print('var153: $var153');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var153 throws');
  }
  try {
    print('var154: $var154');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var154 throws');
  }
  try {
    print('var155: $var155');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var155 throws');
  }
  try {
    print('var156: $var156');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var156 throws');
  }
  try {
    print('var157: $var157');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var157 throws');
  }
  try {
    print('var158: $var158');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var158 throws');
  }
  try {
    print('var159: $var159');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var159 throws');
  }
  try {
    print('var160: $var160');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var160 throws');
  }
  try {
    print('var161: $var161');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var161 throws');
  }
  try {
    print('var162: $var162');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var162 throws');
  }
  try {
    print('var163: $var163');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var163 throws');
  }
  try {
    print('var164: $var164');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var164 throws');
  }
  try {
    print('var165: $var165');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var165 throws');
  }
  try {
    print('var166: $var166');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var166 throws');
  }
  try {
    print('var167: $var167');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var167 throws');
  }
  try {
    print('var168: $var168');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var168 throws');
  }
  try {
    print('var169: $var169');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var169 throws');
  }
  try {
    print('var170: $var170');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var170 throws');
  }
  try {
    print('var171: $var171');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var171 throws');
  }
  try {
    print('var172: $var172');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var172 throws');
  }
  try {
    print('var173: $var173');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var173 throws');
  }
  try {
    print('var174: $var174');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var174 throws');
  }
  try {
    print('var175: $var175');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var175 throws');
  }
  try {
    print('var176: $var176');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var176 throws');
  }
  try {
    print('var177: $var177');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var177 throws');
  }
  try {
    print('var178: $var178');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var178 throws');
  }
  try {
    print('var179: $var179');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var179 throws');
  }
  try {
    print('var180: $var180');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var180 throws');
  }
  try {
    print('var181: $var181');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var181 throws');
  }
  try {
    print('var182: $var182');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var182 throws');
  }
  try {
    print('var183: $var183');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var183 throws');
  }
  try {
    print('var184: $var184');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var184 throws');
  }
  try {
    print('var185: $var185');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var185 throws');
  }
  try {
    print('var186: $var186');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var186 throws');
  }
  try {
    print('var187: $var187');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var187 throws');
  }
  try {
    print('var188: $var188');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var188 throws');
  }

}