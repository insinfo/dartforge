// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 180 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Map<bool, double> var0 = <bool,double>{
  true : 0.7075395798052818,
  false : 0.3826981615213273
};
Int16List? var1 = Int16List.fromList(Uint8ClampedList.fromList(Int8List(1)));
Uint8List var2 = Uint8List.fromList(Int8List(17));
Endian var3 = (Endian.big);
Endian? var4 = (Endian.host);
ByteData var5 = ByteData(2);
ByteData? var6 = ByteData(39);
Int8List var7 = Int8List.fromList(Int16List.fromList(Uint8List.fromList(<int>[-9007199254740992, 40])));
Int8List? var8 = Int8List.fromList(<int>[-11, -41]);
Uint8List var9 = Uint8List.fromList(Int8List.fromList(Uint8ClampedList(39)));
Uint8List? var10 = Uint8List.fromList(Int16List(28));
Uint8ClampedList var11 = Uint8ClampedList(5);
Uint8ClampedList? var12 = Uint8ClampedList(36);
Int16List var13 = Int16List.fromList(Uint64List.fromList(Uint8List(41)));
Int16List? var14 = Int16List.fromList(Uint16List(17));
Uint16List var15 = Uint16List(16);
Uint16List? var16 = Uint16List(24);
Int32List var17 = Int32List(41);
Int32List? var18 = Int32List(32);
Uint32List var19 = Uint32List.fromList(<int>[-92]);
Uint32List? var20 = Uint32List.fromList(<int>[3]);
Int64List var21 = Int64List.fromList(Uint32List(4));
Int64List? var22 = Int64List(42);
Uint64List var23 = Uint64List.fromList(Uint64List(13));
Uint64List? var24 = Uint64List.fromList(Int16List.fromList(Int8List.fromList(Uint64List.fromList(Uint16List(17)))));
Float32List var25 = Float32List(7);
Float32List? var26 = Float32List(32);
Float64List var27 = Float64List(43);
Float64List? var28 = Float64List.fromList(<double>[0.7674857712208496, 0.3981984779124842, 0.2885821966897274, 0.004941287815662276]);
Float32x4List var29 = Float32x4List(3);
Float32x4List? var30 = Float32x4List(16);
Int32x4List var31 = Int32x4List(14);
Int32x4List? var32 = Int32x4List(26);
Float64x2List var33 = Float64x2List(30);
Float64x2List? var34 = Float64x2List(14);
Float32x4 var35 = Float32x4.zero();
Float32x4? var36 = Float32x4.splat(0.25407218669320275);
Int32x4 var37 = Int32x4.fromFloat32x4Bits(Float32x4(0.8331016369765583, 0.1681280632812091, 0.7186314577396055, 0.853835554695453));
Int32x4? var38 = Int32x4.bool(false, false, false, false);
Float64x2 var39 = Float64x2.splat(0.9656614715053988);
Float64x2? var40 = Float64x2.splat(0.6984708511480474);
Deprecated var41 = Deprecated('');
Deprecated? var42 = Deprecated('o');
bool var43 = false;
bool? var44 = true;
double var45 = 0.27826628513519736;
double? var46 = 0.480658872890423;
Duration var47 = Duration();
Duration? var48 = new Duration();
Error var49 = Error();
Error? var50 = Error();
AssertionError var51 = AssertionError(39);
AssertionError? var52 = AssertionError(11);
TypeError var53 = new TypeError();
TypeError? var54 = TypeError();
ArgumentError var55 = ArgumentError(3, ')0\u{1f600}!Z8 ');
ArgumentError? var56 = ArgumentError.value(3, 'e5EF\u{1f600}\u{1f600}e', 11);
RangeError var57 = RangeError.value(49, 'w+', 'd\u{1f600}orTbh');
RangeError? var58 = RangeError.range(25, 23, 37, ')0', 'YU');
IndexError var59 = IndexError(34, 18, '', '\u{1f600}Fpte', 40);
IndexError? var60 = IndexError(42, 47, 'e', '7!\u2665\u{1f600}', 16);
UnsupportedError var61 = UnsupportedError('GeR\u2665');
UnsupportedError? var62 = UnsupportedError(')Y\u2665');
UnimplementedError var63 = UnimplementedError('');
UnimplementedError? var64 = UnimplementedError('@euL3');
StateError var65 = StateError('X2\u2665@');
StateError? var66 = StateError('xZN\u{1f600}');
ConcurrentModificationError var67 = ConcurrentModificationError(28);
ConcurrentModificationError? var68 = ConcurrentModificationError(23);
StackOverflowError var69 = StackOverflowError();
StackOverflowError? var70 = StackOverflowError();
Exception var71 = Exception(35);
Exception? var72 = Exception(28);
FormatException var73 = new FormatException('Qb', 46, 18);
FormatException? var74 = FormatException('7)p', 14, 33);
IntegerDivisionByZeroException var75 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var76 = IntegerDivisionByZeroException();
int var77 = 8589934591;
int? var78 = -24;
Null var79 = null;
Null? var80 = null;
num var81 = 0.3948974741060456;
num? var82 = 0.9004047306366778;
RegExp var83 = RegExp('J2K!em');
RegExp? var84 = RegExp('vOgh');
String var85 = 'M';
String? var86 = 'c)N';
Runes var87 = Runes('Q8v!Q3');
Runes? var88 = Runes('e4gLW');
RuneIterator var89 = RuneIterator('\u2665mt');
RuneIterator? var90 = RuneIterator('');
StringBuffer var91 = StringBuffer(49);
StringBuffer? var92 = StringBuffer(27);
Symbol var93 = Symbol('');
Symbol? var94 = Symbol('uD@\u2665');
List<bool> var95 = <bool>[false, false];
List<bool>? var96 = <bool>[false];
List<double> var97 = <double>[0.6875114832083243, 0.7498747231669612, 0.050980586849496135, 0.5067324948137114, 0.3009473501228602];
List<double>? var98 = <double>[0.7382508061915624];
List<int> var99 = Uint8List.fromList(Uint64List.fromList(Uint32List(6)));
List<int>? var100 = Int64List(10);
List<String> var101 = <String>['E'];
List<String>? var102 = null;
Set<bool> var103 = <bool>{true, false, true, true, true, false};
Set<bool>? var104 = <bool>{false, false};
Set<double> var105 = <double>{0.4453416392430085, 0.4227372947639523, 0.9986002007970018, 0.16167149113671997, 0.7829806062617091, 0.8198901584513469};
Set<double>? var106 = <double>{0.5645126172876421, 0.9117171568443447};
Set<int> var107 = <int>{47, 2, 26, -2147483649};
Set<int>? var108 = <int>{...<int>{-7, -2147483648, 46, -40}};
Set<String> var109 = <String>{'X(&', 'Olixh', 'LRS@Bts', 'dRiG', 'AWR-'};
Set<String>? var110 = <String>{'h)rlf', '@ih', 'O-\u{1f600}\u2665y'};
Expando<bool> var111 = new Expando<bool>('l\u{1f600}');
Expando<bool>? var112 = Expando<bool>('Z');
Expando<double> var113 = Expando<double>('y&xA');
Expando<double>? var114 = new Expando<double>('@');
Expando<int> var115 = Expando<int>('RPYK');
Expando<int>? var116 = Expando<int>('nx');
Expando<String> var117 = Expando<String>('Jxl');
Expando<String>? var118 = Expando<String>('HAfQ#s');
WeakReference<bool> var119 = WeakReference<bool>(true);
WeakReference<bool>? var120 = WeakReference<bool>(true);
WeakReference<double> var121 = WeakReference<double>(0.7218292366552351);
WeakReference<double>? var122 = WeakReference<double>(0.1772979185365705);
WeakReference<int> var123 = WeakReference<int>(25);
WeakReference<int>? var124 = WeakReference<int>(24);
WeakReference<String> var125 = WeakReference<String>('tamo! d');
WeakReference<String>? var126 = WeakReference<String>('\u{1f600}');
Map<bool, bool> var127 = <bool,bool>{
  false : false,
  true : false,
  true : true,
  true : true,
  true : false
};
Map<bool, bool>? var128 = <bool,bool>{
  false : false
};
Map<bool, double> var129 = <bool,double>{
  false : 0.11667884867976985,
  false : 0.16412567369950204,
  false : 0.7684464482048053
};
Map<bool, double>? var130 = <bool,double>{
  false : 0.8822953482322509,
  false : 0.3805300581088804
};
Map<bool, int> var131 = <bool,int>{
  true : 45,
  true : -16,
  false : 2147483648,
  true : 40,
  true : -55,
  true : 2147483649
};
Map<bool, int>? var132 = <bool,int>{
  false : 20,
  false : -26,
  false : -58,
  true : -1
};
Map<bool, String> var133 = <bool,String>{
  false : 'KKl\u{1f600} W\u{1f600}',
  false : '',
  false : ')EK',
  true : '7-o',
  true : '\u2665m'
};
Map<bool, String>? var134 = <bool,String>{
  false : 'RxCk',
  true : '4',
  true : '3gdS0',
  false : 'l'
};
Map<double, bool> var135 = <double,bool>{
  0.07515090592804186 : true,
  0.7621752216803945 : true
};
Map<double, bool>? var136 = <double,bool>{
  0.37146338351422337 : false,
  0.06252896855607448 : true,
  0.9284302567873377 : true,
  0.9949646496326974 : true,
  0.6422276476330291 : true,
  0.28801803307701057 : true
};
Map<double, double> var137 = <double,double>{
  0.8449991376636131 : 0.8246212936299003,
  0.6892920086423621 : 0.5763309276507178,
  0.19368163517222736 : 0.16531461390227298,
  0.438128440331054 : 0.7928068139479696,
  0.8662939304756583 : 0.0036565952902052334
};
Map<double, double>? var138 = <double,double>{
  0.5671898230007063 : 0.9242183509543719,
  0.22387243594579476 : 0.16219861492268717,
  0.39111441774481503 : 0.3019835511904021,
  0.267485277182677 : 0.4554063391563301,
  0.5654208490355781 : 0.8940770318024671
};
Map<double, int> var139 = <double,int>{
  0.5069195149265604 : 9,
  0.4602562576449214 : 9007199254740992,
  0.684315360900949 : -68,
  0.6793995440889075 : -85
};
Map<double, int>? var140 = <double,int>{
  0.02105089037807517 : 30,
  0.5002853581584862 : 14,
  0.8719037517906842 : 8589934591,
  0.3612424998711601 : 37,
  0.3209407518318941 : -85,
  0.6894469760070973 : -39
};
Map<double, String> var141 = <double,String>{
  0.146123187668179 : 'AH'
};
Map<double, String>? var142 = <double,String>{
  0.10727086400555985 : '\u{1f600}Ksot'
};
Map<int, bool> var143 = <int,bool>{
  -46 : true
};
Map<int, bool>? var144 = <int,bool>{
  4 : false,
  39 : false,
  -84 : true,
  -18 : true,
  10 : true,
  17 : false
};
Map<int, double> var145 = <int,double>{
  47 : 0.6888489612175868,
  43 : 0.28848036189206505,
  37 : 0.0007400989316381779
};
Map<int, double>? var146 = <int,double>{
  -56 : 0.5149559238415836,
  -38 : 0.7819909979928606,
  -5 : 0.174482702254529,
  13 : 0.622115715848147,
  43 : 0.8532880007676086
};
Map<int, int> var147 = <int,int>{
  -93 : -54,
  9007199254740992 : 49,
  -81 : -56,
  27 : 25
};
Map<int, int>? var148 = <int,int>{
  -16 : -38,
  -93 : -2147483648,
  -69 : -73,
  -2147483649 : 3,
  -1 : -71,
  -50 : 34
};
Map<int, String> var149 = <int,String>{
  16 : 'F',
  -34 : '\u2665'
};
Map<int, String>? var150 = <int,String>{
  -54 : 'xD4Wy-M'
};
Map<String, bool> var151 = <String,bool>{
  '\u{1f600}P\u2665V ' : true,
  'Xis1m5J' : false,
  'F\u2665LB1t6' : false,
  '&X' : false,
  'Ky2\u2665Dm' : false
};
Map<String, bool>? var152 = <String,bool>{
  'G\u2665' : false,
  'k VH' : false
};
Map<String, double> var153 = <String,double>{
  'p\u2665M5JA\u2665' : 0.5140568106277982
};
Map<String, double>? var154 = <String,double>{
  'MAzX' : 0.2931325452371609,
  '#QeY)im' : 0.637236269756886,
  'BBLA' : 0.368209136116862,
  'r\u2665EO' : 0.9582407495910316,
  '&' : 0.07467356862290009
};
Map<String, int> var155 = <String,int>{
  '5lK8j' : 19,
  '-Q' : 4294967296,
  'M\u2665L' : 25
};
Map<String, int>? var156 = <String,int>{
  'Zp  ' : 38,
  'N' : -43,
  'vG' : 23,
  '3y#\u2665u' : -51
};
Map<String, String> var157 = <String,String>{
  'NYf@v' : '4L\u2665qx',
  'p6' : '',
  'AaMo\u2665' : '431\u{1f600}wj',
  '\u{1f600}5b\u{1f600}hD' : 'GgKUoa',
  ')\u2665' : ''
};
Map<String, String>? var158 = <String,String>{
  'UtX4-v' : '&Frdo'
};
MapEntry<bool, bool> var159 = MapEntry<bool, bool>(true, true);
MapEntry<bool, bool>? var160 = MapEntry<bool, bool>(true, true);
MapEntry<bool, double> var161 = MapEntry<bool, double>(false, 0.46124028543704343);
MapEntry<bool, double>? var162 = MapEntry<bool, double>(false, 0.12165022476061427);
MapEntry<bool, int> var163 = new MapEntry<bool, int>(false, 17);
MapEntry<bool, int>? var164 = MapEntry<bool, int>(false, 6);
MapEntry<bool, String> var165 = MapEntry<bool, String>(true, 'PB&');
MapEntry<bool, String>? var166 = MapEntry<bool, String>(true, 'n\u26653WG\u2665');
MapEntry<double, bool> var167 = new MapEntry<double, bool>(0.04327214640719523, true);
MapEntry<double, bool>? var168 = new MapEntry<double, bool>(0.2571309837155381, false);
MapEntry<double, double> var169 = MapEntry<double, double>(0.3610879897615936, 0.6222240325386209);
MapEntry<double, double>? var170 = MapEntry<double, double>(0.07819257435131532, 0.44081536816835676);
MapEntry<double, int> var171 = MapEntry<double, int>(0.06834314950093556, 46);
MapEntry<double, int>? var172 = MapEntry<double, int>(0.13312376814692362, 12);
MapEntry<double, String> var173 = MapEntry<double, String>(0.1222786599936515, 'J\u{1f600}cB\u{1f600}');
MapEntry<double, String>? var174 = MapEntry<double, String>(0.9527321157590736, 'Efp');
MapEntry<int, bool> var175 = MapEntry<int, bool>(32, true);
MapEntry<int, bool>? var176 = MapEntry<int, bool>(17, true);
MapEntry<int, double> var177 = MapEntry<int, double>(45, 0.1785131427565816);
MapEntry<int, double>? var178 = MapEntry<int, double>(4, 0.20793164031730227);
MapEntry<int, int> var179 = MapEntry<int, int>(41, 31);
MapEntry<int, int>? var180 = MapEntry<int, int>(0, 19);
MapEntry<int, String> var181 = MapEntry<int, String>(46, 'kj7i4\u{1f600}');
MapEntry<int, String>? var182 = MapEntry<int, String>(20, '#D');
MapEntry<String, bool> var183 = MapEntry<String, bool>('wH\u2665zm(t', true);
MapEntry<String, bool>? var184 = MapEntry<String, bool>('zWjxGr', false);
MapEntry<String, double> var185 = new MapEntry<String, double>('', 0.911777487072918);
MapEntry<String, double>? var186 = MapEntry<String, double>('\u2665X#z1z', 0.6606941001980431);
MapEntry<String, int> var187 = MapEntry<String, int>('d1m', 17);
MapEntry<String, int>? var188 = MapEntry<String, int>('sz272', 48);
MapEntry<String, String> var189 = MapEntry<String, String>('Yek', 'prkI(0Z');
MapEntry<String, String>? var190 = MapEntry<String, String>('KO-Tgy1', 'KL-\u2665');

RangeError? foo0(Map<int, bool> par1, Int32x4? par2){
  for (int loc0 = 0;loc0 < 39;loc0++){
    break;

  }
  var33 = var33;  return IndexError(8, 20, '\u{1f600}8', '', 49);
}

extension fooE0 on Map<double, String> {
  @pragma("vm:always-consider-inlining")
  @pragma("vm:prefer-inline")
  MapEntry<String, String>? foo0_Extension0(){
    var108 = <int>{(false ? (Int32x4.wxxw as int) : (-((var77 >>> -60)))), (++var77),     ...<int>{    ...<int>{var7[(Float32x4.zxwy as int)]!, (var77--), 5}, 16}};    return var190;
  }

  @pragma("vm:entry-point")
  Uint32List foo0_Extension1(ConcurrentModificationError? par1, int par2){
    if (par2 >= 40) {
      return Uint32List.fromList(Int32List(35));
    }    var122 ??= var122;    return (Uint32List.fromList((List<int>.empty())));
  }

  @pragma("vm:always-consider-inlining")
  Float64List? foo0_Extension2(){
    return ((bool.fromEnvironment('Ds@A-TY')) ? var28 : Float64List.fromList(<double>[(-(var45))]));
  }


}

extension fooE1 on Float64x2 {
  @pragma("vm:entry-point")
  TypeError foo1_Extension0(Symbol par1, Map<double, String>? par2, Float64x2List par3, int par4){
    if (par4 >= 31) {
      return TypeError();
    }    var95 = <bool>[(!(((Int32x4.fromFloat32x4Bits(Float32x4.fromFloat64x2(Float64x2.zero()))).flagW))), ((!(var43)) ? true : (!(false))), ((var77 >= 9007199254740991) ? var43 : (bool.hasEnvironment((false ? var101[var23[(~(-31))]!]! : 'KDKR')))), <bool>[(false ? true : var111[(Int32x4.yzzy as int)]!), true, (!(true)), var43, (var111[(Int32x4.xyzy as int)]! ? (!(var95[(~((Int32x4.wyyx as int)))]!)) : ((var89).moveNext())), ((false & false) ? var95[(var77++)]! : (bool.parse((var85 * 4)))), true][(var77--)]!];
    for (Float64x2 loc0 in var33){
      {
        AssertionError? loc1 = (true ? var52 : AssertionError(27));
        if (false) {
          var124 ??= (false ? WeakReference<int>(11) : WeakReference<int>(11));
        }
        /// Single-line documentation comment.
        try {
          var89 = RuneIterator('s9Ij');
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          return (((Int32x4.fromFloat32x4Bits(Float32x4.zero())).flagZ) ? TypeError() : (var43 ? TypeError() : (var95[(true ? 47 : (false ? var19[var77]! : (true ? var77 : var7[(--var77)]!)))]! ?           (var39).foo1_Extension0(Symbol('#O)\u{1f600}'), <double,String>{
            (-(var137[0.7028712380029453]!)) : ((var63).toString()),
            0.2292259677955769 : (((var91).toString()) + var85)
          }, Float64x2List(7), par4 + 1) : var53)));
        } finally {
          if (((false ? ((StringBuffer(42)).isNotEmpty) : var43) | (var143[(var43 ? -28 : (-((var77--))))]! ? true : ((var83).isCaseSensitive)))) {
            return (((true ? var143[16]! : var43) ? (!(var95[(Int32x4.zyzx as int)]!)) : (0.6585019570015525 < var45)) ? TypeError() : var53);
          }
        }
      }
      {
        int loc1 = 7;
        while (--loc1 > 0){
          var113 = Expando<double>('Ut');
          /**
           ** Multi-line
           ** documentation comment.
           */
          if (((((var157[((true ? (!((var43 ? var111[8]! : var43))) : var43) ? 'DZ)feSq' : var117[-52]!)]!).padLeft(24, ''))).isEmpty)) {
            var79 = ((var43 | (!(var43))) ? null : null);
          } else {
            var49 = Error();
            var179 = MapEntry<int, int>(43, 20);
          }
        }
      }
    }    return var53;
  }

  @pragma("vm:never-inline")
  IntegerDivisionByZeroException? foo1_Extension1(double? par1, int par2){
    if (par2 >= 49) {
      return IntegerDivisionByZeroException();
    }    var143 = <int,bool>{
      (true ? ((~((Int32x4.ywxy as int))) >> 29) : (var77 >>> var9[(-62 << 45)]!)) : var151[var85]!,
      ((false && false) ? (var77++) : (var77 >>> (-(var139[var45]!)))) : var135[0.48746602122992433]!,
      (++var77) : var95[(-(var13[(false ? -10 : -51)]!))]!,
      (var127[((RuneIterator('tyQR')).movePrevious())]! ? (((!(true)) ? 8589934591 : -2147483648) & (var43 ? var139[0.2493310333002824]! : var155[var117[-87]!]!)) : (47 ^ (Int32x4.zzzx as int))) : var143[(true ? var77 : -73)]!,
      (~(((~(((var95[-23]! && ((RuneIterator('JSk&&')).moveNext())) ? 47 : var77))) & var77))) : (var43 ? (var43 | true) : (var45 > (-((var95[12]! ? var77 : var45))))),
      43 : true,
      -0 : var43
    };
    if (((!(false)) ? ((true ? ((var149).isNotEmpty) : false) & ((<int,String>{
      var19[(var77++)]! : (var85 * 44),
      var77 : ('-V' + ('QQ&' * 10))
    }).isNotEmpty)) : (var43 || var127[true]!))) {
      for (int loc0 = 0;loc0 < 26;loc0++){
        {
          int loc1 = 40;
          while (--loc1 > 0){
            var147 = <int,int>{
              ((16 | (Int32x4.xwzx as int)) << (((((Uri.parseIPv6Address('b', -71, -60))).removeAt((((var45).isNegative) ? var17[-92]! : (var43 ? (Float32x4.zxwx as int) : (var81 ~/ 5)))) as int) ?? (~(loc0))) ?? loc0)) : 46,
              var13[4294967295]! : (~((var77--)))
            };
            var153 = var153;
          }
        }
        if (((StringBuffer(42)).isNotEmpty)) {
          switch (var77){
            case 307072408: {
              switch ((DateTime.saturday as int)){
                case 2728284155: {
                  var154 = <String,double>{
                    (Uri.encodeComponent((var117[(((var78 ?? (var143[(var151['\u2665c)fHzC']! ? (26 | -2147483648) : var131[var127[var43]!]!)]! ? var19[var17[var77]!]! : var7[var23[6442450944]!]!)) ?? var78) ?? (var43 ? var77 : 44))]! * 39))) : var27[-22]!,
                    (((var101[40]! + 'br2(DM\u{1f600}')).padLeft(36, '')) : ((var43 & (((StringBuffer(4)).isEmpty) ? ((<int,String>{
                      -91 : 'apWS'
                    }).isNotEmpty) : (true | true))) ? var45 : 0.8480949745186441),
                    var85 : (tan((-(0.3766015401247341))) as double)
                  };
                  break;
                }
                case 2728284157: {
                  return IntegerDivisionByZeroException();
                  break;
                }
                default: {
                  var64 ??= var63;
                  break;
                }
              }
              break;
            }
            case 307072414: {
              if ((var95[(var77++)]! ^ var43)) {
                var185 = (false ? var185 : var185);
                var124 = WeakReference<int>(2);
              } else {
                /**
                 ** Multi-line
                 ** documentation comment.
                 */
                var73 = ((!((('r2g(6U').endsWith(var141[var45]!)))) ? FormatException('', 16, 1) : var73);
              }
              break;
            }
            case 307072420: {
              var100 = Int32List(31);
              break;
            }
          }
        }
      }
      for (Int32x4 loc0 in Int32x4List(37)){
        var106 = <double>{(double.parse(((var55).toString())) as double), 0.606203884579009};
      }
    } else {
      var20 = ((Uint32List(41)).sublist((~((var78 ?? var115[(++var77)]!))), (false ? 9007199254740992 : (var78 ?? (-(-72))))));
      if ((!(((((0.5628105726646545).isNegative) ? ((true ? false : true) ? true : true) : var43) ^ (var85 == IndexError.withLength(26, 7)))))) {
        if (var143[var2[var77]!]!) {
          var123 = var123;
          {
            int loc0 = 37;
            while (--loc0 > 0){
              /*
               * Multi-line
               * comment.
               */
              for (int loc1 in var17){
                var189 = var189;
                /**
                 ** Multi-line
                 ** documentation comment.
                 */
                var166 ??= MapEntry<bool, String>(false, 'mQ');
              }
              throw ByteData(35);
            }
          }
        } else {
          var68 = ConcurrentModificationError(45);
        }
        // Single-line comment.
((Uint8ClampedList(20)).clear());
      }
    }    return     var39.foo1_Extension1((tan((true ? 0.07550719243694992 : 0.7041837054461795)) as double), par2 + 1);
  }


}

extension fooE2 on Set<String> {
  @pragma("vm:always-consider-inlining")
  double? foo2_Extension0(Expando<String> par1){
    if ((true && ((true ? var95[(-(((var127[var95[18]!]! ? var135[var45]! : var95[(--var77)]!) ? var139[var45]! : -35)))]! : true) ? ((((Int32x4.bool(false, true, true, false) | Int32x4(18, 0, 5, 21)) - new Int32x4(25, 4, 46, 47))).flagY) : true))) {
      try {
((var7).removeRange(var139[var45]!, var77));
        throw ByteData(43);
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        {
          RuneIterator? loc0 = var90;
          return var46;
        }
      }
    }    return (var43 ? (var151[var85]! ? (0.8619907857471016 ?? var25[15]!) : var46) : (asin((double.minPositive as double)) as double));
  }

  @pragma("vm:always-consider-inlining")
  List<String>? foo2_Extension1(List<String>? par1, Float32x4List par2){
    var23 = Uint64List(7);    return var102;
  }

  @pragma("vm:never-inline")
  Expando<String> foo2_Extension2(){
    switch ((++var77)){
      case 420073926: {
        /**
         ** Multi-line
         ** documentation comment.
         */
        return Expando<String>('ABI&K');
        break;
      }
      case 420073927: {
        try {
          var69 = StackOverflowError();
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          /*
           * Multi-line
           * comment.
           */
          var139.forEach((loc0, loc1){
            for (int loc2 = 0;loc2 < 46;loc2++){
              var136 = var135;
              if (false) {
                var141.forEach((loc3, loc4){
                  // Single-line comment.
                  if (var43) {
                    var71 = Exception(19);
                  } else {
                    var158 = var158;
                  }
                });
                {
                  int loc3 = 0;
                  do {
                    var113 = Expando<double>('V+');
                    var124 ??= WeakReference<int>(21);
                  } while (++loc3 < 4);
                }

              }
            }
            return;

          });
        }
        break;
      }
      case 420073928: {
((var9).add((-((~((Float32x4.xzxy as int)))))));
        break;
      }
    }    return Expando<String>('\u{1f600}bZ2u');
  }


}

extension fooE3 on double {
  Duration foo3_Extension0(int par1){
    if (par1 >= 29) {
      return Duration();
    }    print(RuneIterator(''));    return ((true ? (    (var45).foo3_Extension0(par1 + 1) - var47) : ((-(Duration())) - Duration())) ~/ (-61 ~/ var77));
  }

@pragma('ta')
  Float64x2? foo3_Extension1(Map<String, double>? par1, IntegerDivisionByZeroException? par2, WeakReference<bool>? par3){
    for (bool loc0 in var95){
      var179 = MapEntry<int, int>(26, 5);
    }
    return Float64x2(0.9356207124060605, 0.7048546584963499);
  }


}

extension fooE4 on Map<bool, bool> {
  Expando<double>? foo4_Extension0(MapEntry<String, int> par1, int par2){
    if (par2 >= 45) {
      return var114;
    }    for (double loc0 in Float32List.fromList(Float64List.fromList(<double>[0.18322104636571546, 0.7502862592975913]))){
(((false ? var7 : <int>[var77, (-(-2147483648))])).clear());
      throw var153;
    }    return Expando<double>('K');
  }

  Float64List? foo4_Extension1(){
    {
      int loc0 = 0;
      do {
        throw (false ? var37 : ((new Int32x4(17, 22, 36, 40) | Int32x4(48, 6, 28, 36)) ^ ((Int32x4.bool(false, false, true, false) ^ var37) & var37)));
      } while (++loc0 < 17);
    }
    return ((((true ? true : false) ? ((!((var47 >=     var45.foo3_Extension0(0)))) ? Float64List.fromList(<double>[(var25[(~(var7[var11[41]!]!))]! % var77), 0.8291571998455545]) : Float64List(10)) : var27)).sublist(var77, (var78 ?? ((true ? var19[39]! : (false ? ((++var77) << (true ? (var151['\u2665\u{1f600}M0Mj']! ? (Float32x4.wzxz as int) : -86) : var23[(Int32x4.zxxx as int)]!)) : var77)) ^ -84))));
  }

  Exception? foo4_Extension2(int par1){
    if (par1 >= 31) {
      return FormatException('&T', 16, 11);
    }    {
      int loc0 = 2;
      while (--loc0 > 0){
        {
          int loc1 = 22;
          while (--loc1 > 0){
            for (int loc2 in var17){
              if (var151['6j']!) {
                /**
                 ** Multi-line
                 ** documentation comment.
                 */
                var25 = Float32List.fromList(Float64List.fromList(<double>[var137[0.7806807087632422]!, var27[var139[(var45 * loc0)]!]!]));
                var172 ??= (var143[loc0]! ? (var43 ? MapEntry<double, int>(0.04601017774826266, 8) : (true ? var172 : MapEntry<double, int>(0.9426861048484132, 47))) : new MapEntry<double, int>(0.2884959597165899, 47));
              }
            }
            var53 = var53;
          }
        }
        print(var3);
      }
    }    return var75;
  }


}

mixin class X0 {
  List<bool> fld0_0 = <bool>[true, false];

  MapEntry<String, String> foo0_0(MapEntry<String, double> par1){
    switch ((Int32x4.zyzy as int)){
      case 658584644: {
        var177 = new MapEntry<int, double>(30, 0.8024128153613072);
        break;
      }
      case 658584645: {
        try {
          var4 = (Endian.big);
          var75 = IntegerDivisionByZeroException();
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          {
            Uint8ClampedList? loc0 = ((new Uint8ClampedList(11)).sublist(-22, ((((-(((var43 ? var43 : true) ? new Duration() : (-(var47))))) < (var143[var15[(0.3433148779918854 ~/ var45)]!]! ? new Duration() : var47)) ? 40 : (var127[false]! ? (true ? (var43 ? var78 : -43) : (9 ?? ((Float32x4.yzwx as int) ^ var77))) : 44)) ?? var78)));
            var115 = Expando<int>('n');
          }
          /**
           ** Multi-line
           ** documentation comment.
           */
          var175 = (var151[var85]! ? var175 : MapEntry<int, bool>(6, false));
        } finally {
          /// Single-line documentation comment.
          print(var112);
        }
        break;
      }
      case 658584646: {
        /**
         ** Multi-line
         ** documentation comment.
         */
        switch (var77){
          case 4057159243: {
            {
              int loc0 = 0;
              do {
                var150 = <int,String>{
                  (--var77) : ((var45).toStringAsFixed((~(loc0)))),
                  4294967295 : (var43 ? '\u{1f600}h' : var101[var11[loc0]!]!)
                };
              } while (++loc0 < 8);
            }

            break;
          }
          case 4057159247: {
            /*
             * Multi-line
             * comment.
             */
            var145.forEach((loc0, loc1){
              try {
                switch (2){
                  case 4165888171: {
                    /// Single-line documentation comment.
                    throw Float32x4List(21);
                    break;
                  }
                  case 4165888175: {
                    var143 = (var127[var135[(0.6993372717778449 % 0.65507048502669)]!]! ? <int,bool>{
                      49 : false,
                      34 : true,
                      22 : true,
                      -39 : true
                    } : ((!(var43)) ? <int,bool>{
                      4 : true,
                      -90 : false,
                      -47 : false
                    } : <int,bool>{
                      -29 : true,
                      -78 : false,
                      -85 : false,
                      -87 : true,
                      -27 : false
                    }));
                    break;
                  }
                  case 4165888179: {
                    // Single-line comment.
                    var66 ??= StateError('MKf');
                    break;
                  }
                }
                for (int loc2 = 0;loc2 < 8;loc2++){
                  for (String loc3 in (((false ? false : (!(true))) || (!(var43))) ? var101 : <String>['b!Dv#@K', 'twW+', 'tgeHJ-\u{1f600}', ''])){
                    return;

                  }
                }
              } on OutOfMemoryError {
                oom();
              } on StackOverflowError {
                oom();
              } catch (exception, stackTrace) {
                var29[(~(var147[loc0]!))] = (-(((var35).withY(var25[(true ? var9[-37]! : (-((var78 ?? ((true ? var43 : false) ? 2 : -71)))))]!))));
                var21 = Int64List(48);
              }
              var163 = var163;
            });
            break;
          }
          case 4057159251: {
            var159 = MapEntry<bool, bool>(true, true);
            break;
          }
        }
        break;
      }
    }
    return ((!((var143[(-92 >> var77)]! && (!((Duration() > var47)))))) ? MapEntry<String, String>('oJCHa1n', '') : MapEntry<String, String>('c', '4m2qwp'));
  }

  Expando<String> foo0_1(Duration? par1, Set<bool> par2, int par3){
    if (par3 >= 27) {
      return (false ? Expando<String>('\u{1f600}3') : Expando<String>('tO nf-'));
    }    try {
      return Expando<String>('@Rykp');
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      try {
        {
          Endian loc0 = (Endian.big);
          var128 = <bool,bool>{
            var43 : false,
            var43 : (false ? var43 : var127[false]!),
            (var44 ?? var151[var117[48]!]!) : (var45 < (-(0.10982375865691585)))
          };
        }
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        if ((((<int,String>{
          ((-87).toSigned((false ? 2147483647 : 6)) as int) : var85,
          (((true ? var77 : 25) >>> 11) ^ var77) : var133[false]!,
          (RangeError.checkValueInInterval((++var77), 24, (--var77), 'SE\u{1f600}n', var86) as int) : '',
          -62 : (false ? 'aanRJR\u{1f600}' : '0vI'),
          11 : '3\u2665f'
        }).isEmpty) ? (!(var127[var143[(Float32x4.zzxw as int)]!]!)) : ((('4\u{1f600}' + (var149[(-(46))]! * 2))).isEmpty))) {
          for (int loc0 in Uint32List.fromList(Uint16List(39))){
            var184 = var183;
          }
        }
      } finally {
        // Single-line comment.
        var61 = ((var111[-99]! ? ((var27 + var97) == ConcurrentModificationError(47)) : (!(((RuneIterator.at('b@blNlF', 13)).moveNext())))) ? UnimplementedError('s8ynGUZ') : UnsupportedError('+!pF'));
      }
    } finally {
      {
        int loc0 = 0;
        do {
          continue;

        } while (++loc0 < 5);
      }

      print(((var43 && ((Int32x4.fromFloat32x4Bits(Float32x4(0.5064651353162194, 0.31923467832975083, 0.7601550457702289, 0.7037883548840728))).flagW)) ? var183 : MapEntry<String, bool>('g\u2665#qEG', false)));
    }
    switch (18){
      case 2311765892: {
        var185 = var185;
        break;
      }
      case 2311765897: {
        return Expando<String>('\u2665E');
        break;
      }
      case 2311765902: {
        switch ((var77--)){
          case 1998048428: {
            var7 = Int8List.fromList(Int8List.fromList(Uint64List.fromList(Uint32List.fromList(Int16List(31)))));
            break;
          }
          case 1998048431: {
            /*
             * Multi-line
             * comment.
             */
            {
              int loc0 = 10;
              while (--loc0 > 0){
                throw var63;
              }
            }
            break;
          }
          case 1998048434: {
            var131 = <bool,int>{
              true : (-((Int32x4.wzwz as int))),
              true : 35,
              (!(true)) : (--var77)
            };
            break;
          }
        }
        break;
      }
    }    return Expando<String>('\u2665We\u26656y+');
  }

@override
  @pragma("vm:entry-point")
@pragma('0sO')
  ByteData call(Map<int, double> par1, UnimplementedError? par2, int par3){
    if ((!(var111[((++var77) >> ((((RegExp('Ni\u2665p-')).isUnicode) ? (-(9)) : (-(var45))) ~/ var81))]!))) {
      var7 = (true ? Int8List.fromList(Uint8ClampedList(38)) : Int8List.fromList(Uint8ClampedList(39)));
      try {
        {
          Expando<bool>? loc0 = var112;
          var129 = (true ? (var143[(~(var23[(Float32x4.xwxz as int)]!))]! ? ((!(var43)) ? <bool,double>{
            var43 : ((var46 ?? ((Float32x4.zero()).y as double)) ?? (var135[0.5145192971292699]! ? 0.6866909369883553 : var145[-92]!))
          } : <bool,double>{
            true : 0.45412281382537234,
            true : (0.33600068224480806 ?? var153['t#PpMF(']!)
          }) : <bool,double>{
            (true & false) : var45,
            false : var45,
            true : var45,
            var135[0.3384990804982563]! : (0.37397658482380547 * 0.16561381887588145)
          }) : <bool,double>{
            fld0_0[(-97 >> par3)]! : 0.7233207653223399,
            (!((var111[(++var77)]! ? true : true))) : 0.4001067194273191,
            true : (-((true ? (-(0.8996921072795431)) : 0.7848873419928113)))
          });
          if ((!(((var43 ? (!(true)) : true) | ((RegExp('1R)LB')).hasMatch('')))))) {
            var89 = RuneIterator('');
            var99 = (((!(((var85).isNotEmpty))) ? Int32List(45) : ((Uint8List.fromList(Uint8ClampedList.fromList(Int32List.fromList(Uint16List.fromList(Int8List.fromList(Uint8ClampedList.fromList(Int32List(31)))))))).sublist(var115[((IndexError.withLength(39, 0)).length as int)]!, (45 ?? 8)))) + var19);
          }
        }
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        var183 = MapEntry<String, bool>('4ZZPJnO', true);
      }
    } else {
      {
        int loc0 = 0;
        do {
          {
            int loc1 = 32;
            while (--loc1 > 0){
              var172 ??= new MapEntry<double, int>(0.6227968962119695, 26);
              if (true) {
                var87 = ((((ListBase.listToString(Uint64List.fromList(<int>[var155['']!]))) * 23)).runes);
                try {
                  var183 = MapEntry<String, bool>('OEHBO', true);
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  var119 = ((!((var43 ? var43 : (!(true))))) ? WeakReference<bool>(true) : ((!(((new RegExp('oJ@Ffb')).isMultiLine))) ? new WeakReference<bool>(true) : var119));
                  var119 = ((new Duration() >=                   (var45).foo3_Extension0(0)) ? WeakReference<bool>(true) : WeakReference<bool>(false));
                }
              } else {
                var187 = var187;
              }
            }
          }
          var187 = (((((!(var135[var113[(49 ^ (-73 & var139[0.21210901896236234]!))]!]!)) ? (var151[var149[(Float32x4.zxxw as int)]!]! ? 'B\u2665w' : var141[var45]!) : var149[var13[var17[6442450944]!]!]!)).isNotEmpty) ? MapEntry<String, int>('S1\u{1f600}\u2665i', 40) : (var151[var101[(Float32x4.xwzy as int)]!]! ? MapEntry<String, int>('XXupu2', 41) : var187));
        } while (++loc0 < 25);
      }

    }    return ByteData(14);
  }

  void run() {
    {
      int loc0 = 0;
      do {
        for (Int32x4 loc1 in ((var31).sublist((~((var77++))), var78))){
          var6 ??= var5;
          return;

        }
      } while (++loc0 < 11);
    }

  }
}

extension XE0 on X0 {
  @pragma("vm:entry-point")
  Map<bool, int> foo0_Extension0(RegExp par1, RegExp? par2, ConcurrentModificationError par3, int par4){
    if (par4 >= 42) {
      return var131;
    }    var120 = WeakReference<bool>(false);
    if (true) {
      switch (((!((var151['!Ov#S\u2665s']! ? var43 : ((var25[-58]!).isNaN)))) ? ((false ? 29 : -84) << (Int32x4.ywzy as int)) : (-(((var81 + (true ? var77 : -52)) ~/ 44))))){
        case 2835958603: {
          /*
           * Multi-line
           * comment.
           */
          if (((var83).isUnicode)) {
            print(true);
          }
          break;
        }
        case 2835958606: {
          switch ((var43 ? (Float32x4.xyyz as int) : var15[var7[(var77--)]!]!)){
            case 991080495: {
              {
                int loc0 = 0;
                do {
                  var135.forEach((loc1, loc2){
                    var166 = var165;
                    var190 = MapEntry<String, String>('+T&\u2665zZa', 'E\u26658(6Hj');
                  });
                } while (++loc0 < 19);
              }

              break;
            }
            case 991080498: {
              /**
               ** Multi-line
               ** documentation comment.
               */
              print(var68);
              break;
            }
            default: {
              // Single-line comment.
              var3 = (Endian.host);
              break;
            }
          }
          break;
        }
        case 2835958609: {
          // Single-line comment.
          throw var33;
          break;
        }
      }
      if ((false || var43)) {
        var61 = var75;
      } else {
        var89 = var89;
        for (int loc0 = 0;loc0 < 46;loc0++){
          var99 = (var13 ?? var9);
        }
      }
    }    return <bool,int>{
      ((-((var43 ? 0.34463901845772194 : 0.49519083396203933))) >= -13) : (~((Int32x4.xwzy as int))),
      (((var43 ? true : true) ? var43 : (var111[var11[48]!]! || true)) || (var43 | var151['hl-']!)) : (--var77)
    };
  }

  ConcurrentModificationError? foo0_Extension1(int par1){
    if (par1 >= 46) {
      return ConcurrentModificationError(21);
    }    for (int loc0 = 0;loc0 < 31;loc0++){
      {
        int loc1 = 42;
        while (--loc1 > 0){
          print((false ? <String>[var141[(atan(0.4391501498150867) as double)]!, (((Duration() >= Duration()) ? true : true) ? var85 : 'z\u2665e'), ((var127[(0.9955703885333517 >= 23)]! || false) ? '1eF' : '('), '', var157[var85]!] : (true ? <String>[var85, var101[loc0]!] : <String>[((false ? var85 : (var43 ? 'D3zz7' : 'j')) * 35), var85, 'huIgF', ((IndexError.withLength(41, 43)).toString())])));
((var89).reset((~(var147[31]!))));
        }
      }
    }    return ((!(true)) ?     foo0_Extension1(par1 + 1) : ConcurrentModificationError(2));
  }

  @pragma("vm:never-inline")
  IndexError foo0_Extension2(Map<String, int> par1, int par2){
    if (par2 >= 37) {
      return var59;
    }    var132 = (true ? <bool,int>{
      var135[(-(var45))]! : (Float32x4.yxxw as int),
      ((var102 ?? <String>[var101[var19[(~(var77))]!]!, var85]) == var27) : var19[(Float32x4.zywy as int)]!,
      var43 : ((var95[var23[var77]!]! ? ((((Float32x4.fromFloat64x2(Float64x2(0.3401867865918001, 0.055062564345429554))).greaterThan(var29[-25]!))).flagZ) : var111[(Float32x4.xwyx as int)]!) ? var77 : 2),
      false : (true ? var77 : var77),
      true : (((var37).flagW) ? 28 : (~(var139[var45]!))),
      var151['N\u26652']! : (var77++)
    } : var132);    return IndexError.withLength(42, 9);
  }


}

class X1 with X0 {
  StackOverflowError fld1_0 = new StackOverflowError();
  Null? fld1_1 = null;
  Map<String, bool>? fld1_2 = <String,bool>{
    'QHi\u2665' : false,
    'WvP' : true,
    'kc)' : true,
    '\u{1f600}' : false
  };

  @pragma("vm:prefer-inline")
  ConcurrentModificationError? foo0_Extension1(int par1){
    if (par1 >= 14) {
      return ((false | false) ? ConcurrentModificationError(1) : ConcurrentModificationError(20));
    }    var178 ??= var177;    return ConcurrentModificationError(27);
  }

  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  ArgumentError foo1_0(int par1){
    if (par1 >= 21) {
      return RangeError.value(0.0986539059102266, 'I', 'm#0\u2665A');
    }    var149.forEach((loc0, loc1){
      {
        int loc2 = 29;
        while (--loc2 > 0){
          for (int loc3 = 0;loc3 < 27;loc3++){
            var71 = new Exception(24);
            var29 = (((((((Int32x4.fromFloat32x4Bits(Float32x4.fromFloat64x2(Float64x2.fromFloat32x4(Float32x4.splat(0.07358856552279613))))).withFlagY((var95[(var43 ? -63 : loc2)]! && true)))).shuffle((~(2147483648))))).flagW) ? ((Float32x4List(48)).sublist((Float32x4.zzyy as int), -64)) : (var127[(var43 ? var43 : ((var117[var77]!).isNotEmpty))]! ? ((Float32x4List(10)).sublist((var77--), var78)) : Float32x4List(24)));
          }
        }
      }
      if (true) {
        switch ((var43 ? ((!(((!(true)) & (!((!(((var31[(var77--)]!).flagW)))))))) ? (var77++) : ((!(var127[true]!)) ? 3 : ((-(var11[var115[(var77++)]!]!)) & (var78 ?? var115[(-(0))]!)))) : (Int32x4.ywwy as int))){
          case 3162311864: {
            var134 = <bool,String>{
              false : 'ID)N',
              true : 'rj',
              true : 'mL',
              true : 'Xs',
              true : '\u2665HzT!',
              false : 'j'
            };
            break;
          }
          case 3162311872: {
            return;

            break;
          }
          case 3162311880: {
            var68 = new ConcurrentModificationError(34);
            break;
          }
        }
      } else {
        if (false) {
          var33 = Float64x2List(18);
          var22 = var21;
        } else {
          throw new Expando<int>('MHrNT9');
        }
      }
    });
    var125 = WeakReference<String>('DmlL');    return ((((!(((var37).flagZ))) ? (-(Duration())) : Duration()) >= (Duration() + var47)) ?     foo1_0(par1 + 1) : ArgumentError.notNull('\u26653!W\u{1f600}@'));
  }

  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
  MapEntry<bool, bool>? foo1_1(MapEntry<bool, double> par1, int par2){
    if (par2 >= 34) {
      return ((!((var43 ? var43 : false))) ? MapEntry<bool, bool>(true, true) : var160);
    }    // Single-line comment.
    var147.forEach((loc0, loc1){
      {
        int loc2 = 0;
        do {
          {
            UnsupportedError? loc3 = var75;
            var95[(var77--)] = false;
          }
          return;

        } while (++loc2 < 11);
      }

    });
((Int64List.fromList(Int8List.fromList(Uint64List(21)))).insert((var77--), -89));    return MapEntry<bool, bool>(false, false);
  }

  @pragma("vm:entry-point")
  MapEntry<double, double>? foo1_2(MapEntry<bool, int> par1, Expando<double> par2, Map<bool, int> par3){
    return MapEntry<double, double>(0.32408678788655954, 0.0918487515270916);
  }

@override
@pragma('D')
  ByteData call(Map<int, double> par1, UnimplementedError? par2, int par3){
    if (par3 >= 19) {
      return var5;
    }    throw var155;
  }

  void run() {
    super.run();
    try {
      var186 = MapEntry<String, double>('(z6NX\u{1f600}Z', 0.201709190066231);
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      if (false) {
        var104 = null;
        if (false) {
          var104 = <bool>{true, false, false, true, true, true};
        } else {
          print(MapEntry<String, bool>('+3T', false));
          // Single-line comment.
          {
            RuneIterator? loc0 = var90;
            /**
             ** Multi-line
             ** documentation comment.
             */
            switch (((((var89).moveNext()) & (!(var43))) ? var23[40]! : (Int32x4.zyyz as int))){
              case 994716857: {
                try {
                  /*
                   * Multi-line
                   * comment.
                   */
                  var151.forEach((loc1, loc2){
                    var110 = <String>{'Y-&9o', '\u2665L7t', 'LSs', 'wNa\u{1f600}ow7', '\u{1f600}4', 'z(C\u2665'};
                    try {
                      var87 = Runes('i \u2665\u{1f600}c4T');
                    } on OutOfMemoryError {
                      oom();
                    } on StackOverflowError {
                      oom();
                    } catch (exception, stackTrace) {
                      var159 = var159;
                      var140 = var140;
                    }
                  });
                  var174 ??= var173;
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  var27 = Float64List.fromList(Float32List.fromList(Float32List(14)));
                  var81 += -26;
                } finally {
                  var71 = Exception(29);
                  /**
                   ** Multi-line
                   ** documentation comment.
                   */
                  var79 = null;
                }
                break;
              }
              case 994716867: {
                var84 = var83;
                break;
              }
              case 994716877: {
                var2 = Uint8List(26);
                break;
              }
            }
            var63 = UnimplementedError('J)');
          }
        }
      }
      /**
       ** Multi-line
       ** documentation comment.
       */
      throw Expando<String>('\u{1f600}\u{1f600}H8F');
    }
  }
}

extension XE1 on X1 {
  Float64List? foo1_Extension0(StringBuffer? par1, Map<String, bool>? par2, Int64List? par3, int par4){
    if (par4 >= 18) {
      return Float64List.fromList(Float64List(36));
    }    if (((((Int32x4.bool(false, false, true, false)).flagX) || (bool.parse(var85))) || (var143[(var13[var9[-65]!]! >>> (-(-66)))]! ? var95[var11[-9]!]! : (!(var135[0.39648158351398555]!))))) {
      switch ((Float32x4.yxxw as int)){
        case 1683752695: {
          /// Single-line documentation comment.
          return Float64List.fromList(Float32List.fromList(Float32List(14)));
          break;
        }
        case 1683752697: {
          if ((((false | (var43 ? (!((false && ((var37).flagY)))) : var43)) || (!(('QL6b\u2665@' == var33)))) & (var111[14]! ? var43 : (!(var43))))) {
            var92 ??= var92;
            switch ((-5 << -34)){
              case 3612951734: {
                var103 = <bool>{var111[(--var77)]!, false, ((var101[(--var77)]!).endsWith(((!(var127[true]!)) ? var85 : var101[(var43 ? (-74 >>> (~((var77++)))) : var131[false]!)]!))), false};
                break;
              }
              case 3612951737: {
                var106 = <double>{(-(var153['0AhKg\u2665w']!)), (((var31[49]!).flagX) ? ((false | ((new RegExp('m1')).isUnicode)) ? (-(((var45).ceilToDouble() as double))) : 0.1731931813502926) : (double.maxFinite as double))};
                break;
              }
              default: {
                /*
                 * Multi-line
                 * comment.
                 */
                {
                  int loc0 = 0;
                  do {
                    var93 = var93;
                    var52 = AssertionError(46);
                  } while (++loc0 < 43);
                }

                break;
              }
            }
          } else {
            /*
             * Multi-line
             * comment.
             */
            var106 = (false ? <double>{(var46 ?? var45), 0.8654548825784053} : <double>{((((Float32x4.ywxx as int) >> (++var77))).ceilToDouble() as double), (var137[0.2747996105644529]! * (-(var81)))});
          }
          break;
        }
        default: {
          for (int loc0 = 0;loc0 < 29;loc0++){
            switch ((var43 ? (~((var77++))) : (-(((true ? (false | var111[(++var77)]!) : false) ? (Float32List.bytesPerElement as int) : var147[loc0]!))))){
              case 4046743203: {
                var186 ??= var186;
                break;
              }
              case 4046743204: {
                var156 = <String,int>{
                  ((((!(var43)) ? 'olUy\u{1f600}\u{1f600}c' : var101[(~((~(loc0))))]!) + '') + ((new UnimplementedError('m')).toString())) : (Float32x4.yyxz as int)
                };
                break;
              }
              case 4046743205: {
                try {
                  // Single-line comment.
                  var112 ??= Expando<bool>('HG#-!');
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  var5 = ByteData(35);
                  var47 -= Duration();
                }
                break;
              }
            }
            for (int loc1 = 0;loc1 < 0;loc1++){
              if (var111[(29 ~/ var81)]!) {
                print(var115);
                var53 = new TypeError();
              }
              var56 = ArgumentError.notNull('LNLSXP');
            }
          }
          break;
        }
      }
    } else {
      /// Single-line documentation comment.
      {
        MapEntry<int, int> loc0 = MapEntry<int, int>(37, 38);
        var74 ??= var73;
        var57 = IndexError(48, 17, 'z!fqLa', '3YZVj)\u{1f600}', 47);
      }
    }    return Float64List(49);
  }

  Uint64List? foo1_Extension1(Map<int, String> par1, Map<int, bool> par2, MapEntry<String, double> par3){
    if ((!(false))) {
      if ((!((var43 || (false ? var111[-96]! : true))))) {
        switch ((false ? (var13[var77]! >> (Int32x4.wzzw as int)) : ((~((++var77))) >> (-((true ? 3 : -78)))))){
          case 3882167326: {
            var57 = ((var95[14]! ? (true ? (8589934591 < (-((var135[0.6923929949536155]! ? var77 : var45)))) : true) : false) ? (var43 ? IndexError.withLength(25, 24) : var57) : var57);
            break;
          }
          case 3882167335: {
            switch (((++var77) >>> (var77++))){
              case 905435001: {
                var139 = <double,int>{
                  (((ln10 as double) * var77) % var81) : (35 ?? (-42 & (35 & 10))),
                  var145[32]! : (++var77),
                  (false ? var45 : var45) : -95,
                  (-(var27[-25]!)) : var7[(~(var19[-51]!))]!,
                  (((var45).toDouble() as double) * var77) : 0
                };
                break;
              }
              case 905435006: {
                if ((((!(var43)) ? (var95 == Expando<bool>('c9-')) : ((!(((RuneIterator.at('HDj ', 14)).movePrevious()))) ^ (!(var43)))) ^ var43)) {
                  var20 = (((((true ? var31[(var23[var21[(var77 << (-(-56)))]!]! >> 16)]! : Int32x4(6, 28, 37, 35))).flagX) & ((RuneIterator.at('lX6)uP', 7)).moveNext())) ? (Uint32List.fromList((<int>[var131[var43]!, var77, (-(4294967297))] ?? Uint64List.fromList(Uint8ClampedList.fromList(Uint16List(39)))))) : (((((var37).flagY) ? Uint32List(49) :                   fooE0(var141).foo0_Extension1(var68, 0))).sublist(((!((!(var143[var77]!)))) ? ((((var107).add((44 & -4))) ? var143[-81]! : ((<int>{(false ? (-4294967296 | var77) : (~(var77)))}).add(-21))) ? var77 : (var77++)) : (0.6445896387177501 ~/ 0.8425715296943042)), (((var85).isEmpty) ? var78 : 30))));
                }
                break;
              }
              default: {
                switch (var7[(Int32x4.wzyw as int)]!){
                  case 1707779667: {
                    var123 = (((true ? var43 : true) && (!(true))) ? var123 : (var135[var129[false]!]! ? var123 : WeakReference<int>(26)));
                    break;
                  }
                  case 1707779671: {
                    var58 ??= IndexError(25, 9, 'kF', 'VZsuI', 35);
                    break;
                  }
                  default: {
                    var21 = var21;
                    break;
                  }
                }
                break;
              }
            }
            break;
          }
          default: {
            switch (-30){
              case 4195799271: {
                var126 = WeakReference<String>('Ji8');
                break;
              }
              case 4195799276: {
                var16 = var15;
                break;
              }
              default: {
                switch (((Int32x4.ywxz as int) & ((!(var151['8G9PZ']!)) ? -1 : (-((~(-62))))))){
                  case 1498435736: {
                    throw var59;
                    break;
                  }
                  case 1498435742: {
                    var147 = (false ? (((false ? var43 : true) || true) ? <int,int>{
                      34 : -4294967296,
                      ((0.2749984666199573 - var45) ~/ -9007199254740992) : (Float32x4.yzyy as int)
                    } : <int,int>{
                      var99[((-(-92)) ~/ var45)]! : (var77++),
                      (var139[0.80922225922479]! & -89) : ((var77--) & 29),
                      10 : (-((~(var77)))),
                      2147483648 : (++var77)
                    }) : <int,int>{
                      (Int32x4.zzzw as int) : var77
                    });
                    break;
                  }
                  case 1498435748: {
                    var13 = Int16List(11);
                    break;
                  }
                }
                break;
              }
            }
            break;
          }
        }
        if ((!(true))) {
          return var24;
        }
      } else {
        {
          int loc0 = 0;
          do {
            try {
              var21 = Int64List(18);
            } on OutOfMemoryError {
              oom();
            } on StackOverflowError {
              oom();
            } catch (exception, stackTrace) {
              var137 = <double,double>{
                (-((-(0.06539953045049929)))) : (-(((bool.parse((true ? var117[((var11[loc0]! >>> (var77 >> (Float32x4.yzzx as int))) << 12)]! : var85))) ? (double.nan as double) : (var97[(++var77)]! - 0))))
              };
            }
          } while (++loc0 < 9);
        }

      }
    }
    try {
      /**
       ** Multi-line
       ** documentation comment.
       */
      throw Float64List(47);
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      var16 = var16;
      if (false) {
        var145.forEach((loc0, loc1){
          throw var145;
        });
      } else {
        throw RangeError(23);
      }
    }    return var24;
  }

  StackOverflowError? foo1_Extension2(int par1){
    if (par1 >= 2) {
      return var70;
    }    var137.forEach((loc0, loc1){
      if ((!(((var43 ? (false & true) : ((-((-(42)))) >= 0.16272772745637332)) || (false ? (!((!(var43)))) : (!(true))))))) {
        var176 = new MapEntry<int, bool>(29, false);
      }
      print((var43 ? <String>{'dX\u2665A5', '@r(m', ''} : <String>{'\u2665ILXG', '93Fh'}));
    });    return var70;
  }


}

main() {
  try {
    foo0(var143, (Int32x4.fromFloat32x4Bits(Float32x4.zero()) ?? new Int32x4(8, 16, 20, 25)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    fooE0(var141).foo0_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var141).foo0_Extension0() throws');
  }
  try {
    fooE0(var141).foo0_Extension1(ConcurrentModificationError(1), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var141).foo0_Extension1() throws');
  }
  try {
    var141.foo0_Extension2();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var141.foo0_Extension2() throws');
  }
  try {
    (var39).foo1_Extension0((Symbol.empty), <double,String>{
      0.8176170690094411 : 'NF\u2665\u{1f600}\u{1f600}'
    }, var33, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var39).foo1_Extension0() throws');
  }
  try {
    (var39).foo1_Extension1(0.5216529468896108, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var39).foo1_Extension1() throws');
  }
  try {
    (var109).foo2_Extension0(Expando<String>('G)@@bh'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var109).foo2_Extension0() throws');
  }
  try {
    var109.foo2_Extension1(var102, Float32x4List(26));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var109.foo2_Extension1() throws');
  }
  try {
    var109.foo2_Extension2();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var109.foo2_Extension2() throws');
  }
  try {
    var45.foo3_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var45.foo3_Extension0() throws');
  }
  try {
    (var45).foo3_Extension1((var95[48]! ? <String,double>{
      'n&pV' : 0.06994870118021601,
      'YK' : 0.8854849273484316
    } : <String,double>{
      '-HG' : 0.20233029617538867,
      '-\u{1f600}\u{1f600}\u26655\u{1f600}' : 0.5803269147833469,
      'k26' : 0.46516909876214463,
      'j' : 0.9969195543571971
    }), var76, WeakReference<bool>(true));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var45).foo3_Extension1() throws');
  }
  try {
    fooE4(var127).foo4_Extension0(MapEntry<String, int>('n', 28), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var127).foo4_Extension0() throws');
  }
  try {
    fooE4(var127).foo4_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var127).foo4_Extension1() throws');
  }
  try {
    var127.foo4_Extension2(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var127.foo4_Extension2() throws');
  }

  try {
    X0().foo0_0(MapEntry<String, double>('\u{1f600}V0W', 0.8984151706631421));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0().foo0_1(Duration(), <bool>{true, false, true, false}, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_1 throws');
  }
  try {
    X0()(<int,double>{
      2147483648 : 0.25530738015598153,
      34 : 0.06934741850909054,
      24 : 0.26449783100101854,
      -68 : 0.7865747171720864
    }, var64, ((var59).length as int));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    XE0(X0()).foo0_Extension0(RegExp('I'), RegExp('goEW4p'), ConcurrentModificationError(48), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE0(X0()).foo0_Extension0 throws');
  }
  try {
    XE0(X0()).foo0_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE0(X0()).foo0_Extension1 throws');
  }
  try {
    X0().foo0_Extension2(((!(var43)) ? <String,int>{
      '9GB' : -68,
      '+(UU' : 4294967296,
      'd5I' : -44
    } : ((false ? var95[9007199254740991]! : (((0.3348841540301649).isFinite) ? false : ((var145[var21[(var77 >>> var19[2]!)]!]!).isFinite))) ? <String,int>{
      'P\u{1f600}' : -65,
      'A' : 39,
      '' : -28
    } : <String,int>{
      '6y\u{1f600}' : -56,
      'kqE' : -1,
      'Ud' : 37
    })), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension2 throws');
  }
  try {
    X1().foo1_0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_0 throws');
  }
  try {
    X1().foo1_1(var161, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_1 throws');
  }
  try {
    X1().foo1_2(MapEntry<bool, int>(true, 30), ((25 < (-(0.986301777900273))) ? Expando<double>('U0UT-5') : var113), (var127[false]! ? var131 : <bool,int>{
      true : 10,
      false : 9007199254740992
    }));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_2 throws');
  }
  try {
    X1()(<int,double>{
      -8 : 0.09786655251015697,
      -9 : 0.025188540248951896,
      9007199254740992 : 0.11903497287874032
    }, var64, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    X1().foo1_Extension0(StringBuffer(7), <String,bool>{
      '(#' : false,
      'XjGQq' : false
    }, Int64List.fromList(Uint16List.fromList(Uint64List(36))), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension0 throws');
  }
  try {
    (X1()).foo1_Extension1(var149, <int,bool>{
      19 : true,
      2147483649 : false
    }, (var143[var77]! ? new MapEntry<String, double>('m', 0.5765193461197476) : MapEntry<String, double>('E!md', 0.02827973472109835)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X1()).foo1_Extension1 throws');
  }
  try {
    X1().foo1_Extension2(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension2 throws');
  }
  try {
    X0().foo0_0(MapEntry<String, double>('&T+J\u2665', 0.02504662812989711));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X1().run();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().run() throws');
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
  try {
    print('var189: $var189');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var189 throws');
  }
  try {
    print('var190: $var190');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var190 throws');
  }

}