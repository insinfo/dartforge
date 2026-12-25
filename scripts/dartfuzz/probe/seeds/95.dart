// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 95 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
MapEntry<double, bool> var0 = MapEntry<double, bool>(0.1384041053277001, true);
MapEntry<bool, double> var1 = MapEntry<bool, double>(true, 0.7193570708455826);
Map<String, String>? var2 = <String,String>{
  'nj\u{1f600}5oRM' : 'ca',
  '' : ''
};
Endian var3 = (Endian.little);
Endian? var4 = (Endian.big);
ByteData var5 = ByteData(33);
ByteData? var6 = ByteData(24);
Int8List var7 = Int8List(16);
Int8List? var8 = Int8List.fromList(Uint16List(32));
Uint8List var9 = Uint8List.fromList(Uint64List.fromList(Uint32List(5)));
Uint8List? var10 = Uint8List.fromList(Int8List(40));
Uint8ClampedList var11 = Uint8ClampedList(20);
Uint8ClampedList? var12 = Uint8ClampedList.fromList(Int64List(27));
Int16List var13 = Int16List.fromList(Int16List(28));
Int16List? var14 = Int16List(21);
Uint16List var15 = new Uint16List(46);
Uint16List? var16 = Uint16List.fromList(Uint8ClampedList(31));
Int32List var17 = Int32List.fromList(Int8List.fromList(Uint64List.fromList(Uint64List.fromList(Int16List.fromList(Uint64List(20))))));
Int32List? var18 = Int32List.fromList(Uint8List.fromList(Uint16List(29)));
Uint32List var19 = new Uint32List(4);
Uint32List? var20 = Uint32List(20);
Int64List var21 = Int64List(22);
Int64List? var22 = Int64List.fromList(new Int8List(45));
Uint64List var23 = Uint64List(32);
Uint64List? var24 = Uint64List.fromList(Uint16List(14));
Float32List var25 = Float32List(30);
Float32List? var26 = Float32List.fromList(Float64List(29));
Float64List var27 = Float64List.fromList(Float64List(39));
Float64List? var28 = Float64List.fromList(Float32List.fromList(Float64List.fromList(Float32List(36))));
Float32x4List var29 = Float32x4List(35);
Float32x4List? var30 = Float32x4List(49);
Int32x4List var31 = Int32x4List(47);
Int32x4List? var32 = Int32x4List(30);
Float64x2List var33 = Float64x2List(11);
Float64x2List? var34 = Float64x2List(32);
Float32x4 var35 = Float32x4.fromFloat64x2(Float64x2.zero());
Float32x4? var36 = Float32x4.fromFloat64x2(Float64x2.splat(0.5445282435711921));
Int32x4 var37 = Int32x4.fromFloat32x4Bits(Float32x4(0.6919899032423549, 0.2802935101479932, 0.0162467035153806, 0.4726945021190586));
Int32x4? var38 = Int32x4.fromFloat32x4Bits(Float32x4.splat(0.03973801227747675));
Float64x2 var39 = Float64x2.splat(0.515859487931758);
Float64x2? var40 = Float64x2.zero();
Deprecated var41 = Deprecated('j');
Deprecated? var42 = Deprecated(')WSvT');
bool var43 = true;
bool? var44 = false;
double var45 = 0.702137736157005;
double? var46 = 0.6952478351777819;
Duration var47 = Duration();
Duration? var48 = Duration();
Error var49 = Error();
Error? var50 = Error();
AssertionError var51 = AssertionError(20);
AssertionError? var52 = AssertionError(19);
TypeError var53 = TypeError();
TypeError? var54 = TypeError();
ArgumentError var55 = ArgumentError(2, 'p)3eR5');
ArgumentError? var56 = ArgumentError.value(31, '2rhV\u2665J', 23);
RangeError var57 = RangeError.range(0.5320774862002855, 20, 15, 'jgng', 'ZK&tX(r');
RangeError? var58 = RangeError.value(0.47999132819696644, '5', 'xfh');
IndexError var59 = IndexError(31, 45, 'j\u2665', 'hVow', 41);
IndexError? var60 = IndexError(41, 41, 'Pm', '1B5', 4);
UnsupportedError var61 = UnsupportedError('i!sxd');
UnsupportedError? var62 = UnsupportedError('');
UnimplementedError var63 = UnimplementedError('v-SJffZ');
UnimplementedError? var64 = UnimplementedError('L');
StateError var65 = StateError('\u{1f600}Imap');
StateError? var66 = new StateError('ZzD\u{1f600}');
ConcurrentModificationError var67 = ConcurrentModificationError(11);
ConcurrentModificationError? var68 = ConcurrentModificationError(6);
StackOverflowError var69 = StackOverflowError();
StackOverflowError? var70 = StackOverflowError();
Exception var71 = new Exception(18);
Exception? var72 = Exception(43);
FormatException var73 = new FormatException('mhPS', 1, 30);
FormatException? var74 = FormatException('UFQxR5D', 48, 3);
IntegerDivisionByZeroException var75 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var76 = new IntegerDivisionByZeroException();
int var77 = -23;
int? var78 = 9007199254740991;
Null var79 = null;
Null? var80 = null;
num var81 = 2147483649;
num? var82 = 0.5868336124222753;
RegExp var83 = RegExp('');
RegExp? var84 = RegExp('\u2665x');
String var85 = '1S';
String? var86 = '';
Runes var87 = Runes('\u{1f600}+gEBP');
Runes? var88 = Runes('\u{1f600}D66b');
RuneIterator var89 = RuneIterator.at('', 17);
RuneIterator? var90 = RuneIterator.at('fG', 7);
StringBuffer var91 = StringBuffer(26);
StringBuffer? var92 = StringBuffer(16);
Symbol var93 = Symbol('U');
Symbol? var94 = Symbol('\u{1f600}');
List<bool> var95 = <bool>[false, false];
List<bool>? var96 = <bool>[false, false, true];
List<double> var97 = Float64List(39);
List<double>? var98 = <double>[0.5431833638363855];
List<int> var99 = Uint32List.fromList(Uint8ClampedList(44));
List<int>? var100 = null;
List<String> var101 = <String>[')QV6', 'Ein ', '8p7zZ'];
List<String>? var102 = <String>['e#&4L!!', 'LUeDOiy', 'GZZhIF', 'jz-', '9qi2'];
Set<bool> var103 = <bool>{true, false, true, false};
Set<bool>? var104 = <bool>{true, false, true, true, true};
Set<double> var105 = <double>{0.9585525745563109, 0.9288507544933398, 0.10083688891098597, 0.5422176801154878, 0.9634418757871915};
Set<double>? var106 = <double>{0.14665495909988613, 0.7264306329549346, 0.582009516181812, 0.40409579284804475, 0.7857869483827862, 0.21367394593499078};
Set<int> var107 = <int>{46, 38};
Set<int>? var108 = <int>{-65};
Set<String> var109 = <String>{'v\u{1f600}pPnuQ', '\u{1f600}', 'P3Kel', 'gXRP', '(dwSJ'};
Set<String>? var110 = <String>{'ZK1jf', '3', '', 'SqSs', 'zXqh', '\u{1f600}AT'};
Expando<bool> var111 = Expando<bool>('6@D\u{1f600}T');
Expando<bool>? var112 = new Expando<bool>('gbHAOf');
Expando<double> var113 = Expando<double>('T');
Expando<double>? var114 = Expando<double>('m3ZY');
Expando<int> var115 = Expando<int>('');
Expando<int>? var116 = Expando<int>('m9\u{1f600}&n(');
Expando<String> var117 = Expando<String>('Mv&W0h');
Expando<String>? var118 = new Expando<String>('\u{1f600}Yt-t');
WeakReference<bool> var119 = WeakReference<bool>(true);
WeakReference<bool>? var120 = WeakReference<bool>(true);
WeakReference<double> var121 = WeakReference<double>(0.02584184894339492);
WeakReference<double>? var122 = new WeakReference<double>(0.5953851085338953);
WeakReference<int> var123 = WeakReference<int>(10);
WeakReference<int>? var124 = WeakReference<int>(36);
WeakReference<String> var125 = WeakReference<String>('');
WeakReference<String>? var126 = WeakReference<String>('GZLHEzZ');
Map<bool, bool> var127 = <bool,bool>{
  false : false,
  true : true,
  true : true
};
Map<bool, bool>? var128 = <bool,bool>{
  false : true,
  false : false,
  true : true
};
Map<bool, double> var129 = <bool,double>{
  false : 0.6645602907648078,
  false : 0.4650390565841771,
  true : 0.34476518592759986,
  true : 0.15571689476816875,
  false : 0.5265155937993641
};
Map<bool, double>? var130 = <bool,double>{
  false : 0.27590970552544813
};
Map<bool, int> var131 = <bool,int>{
  false : 4294967295,
  true : -24,
  true : -55
};
Map<bool, int>? var132 = <bool,int>{
  true : -22
};
Map<bool, String> var133 = <bool,String>{
  false : 'd8',
  false : ''
};
Map<bool, String>? var134 = <bool,String>{
  true : '9d345\u2665',
  true : 'hFscf'
};
Map<double, bool> var135 = <double,bool>{
  0.7969286665846137 : false,
  0.3487213414459388 : true,
  0.7301772212251642 : false,
  0.680887478263735 : false
};
Map<double, bool>? var136 = <double,bool>{
  0.5859392526848051 : false,
  0.7408139795079931 : true
};
Map<double, double> var137 = <double,double>{
  0.31337231445528735 : 0.1342008007790697,
  0.3926402316579837 : 0.6710735090492499,
  0.196778961072976 : 0.13409491334301382
};
Map<double, double>? var138 = <double,double>{
  0.45844090641049284 : 0.6583433402776105,
  0.1458914235324147 : 0.1265951258208884,
  0.2846148819791362 : 0.45660403565108054
};
Map<double, int> var139 = <double,int>{
  0.26214477784595835 : 2147483647,
  0.456475364421873 : -5,
  0.5636490414766495 : -65,
  0.6244331494217791 : -2147483649,
  0.277765796813325 : 10
};
Map<double, int>? var140 = <double,int>{
  0.5063084939822513 : 40,
  0.8096636195572648 : -99,
  0.2062568066347823 : 31,
  0.20147828339061713 : 22,
  0.6882254148139682 : 4294967297
};
Map<double, String> var141 = <double,String>{
  0.08081045667372322 : 'D',
  0.14031461666464495 : '+\u{1f600}',
  0.4447807939804921 : 'aMfP',
  0.37741780655791524 : '',
  0.023919176648870888 : 'Xd\u2665fS',
  0.8621162959644932 : 'aFscr'
};
Map<double, String>? var142 = <double,String>{
  0.5564588067889689 : '\u{1f600}B56',
  0.8687857990180258 : '1)#HD#',
  0.7135925045512398 : 'g\u2665OX\u2665P',
  0.36559052838962025 : 'f'
};
Map<int, bool> var143 = <int,bool>{
  -46 : true,
  19 : true,
  29 : false,
  49 : false,
  7 : false
};
Map<int, bool>? var144 = <int,bool>{
  41 : false,
  -66 : true,
  34 : false,
  -24 : false,
  -50 : true,
  -50 : false
};
Map<int, double> var145 = <int,double>{
  32 : 0.20429790816377036,
  4294967297 : 0.09119272546639012,
  36 : 0.8896582945694598,
  25 : 0.4114897926830132
};
Map<int, double>? var146 = <int,double>{
  -84 : 0.06557659926016479,
  -34 : 0.8092057933554709,
  -4294967296 : 0.6627420199403405,
  -87 : 0.18320149536398223,
  28 : 0.9808475274720149
};
Map<int, int> var147 = <int,int>{
  -85 : -85,
  4 : -82,
  -12 : 36
};
Map<int, int>? var148 = <int,int>{
  -40 : -70,
  43 : 40
};
Map<int, String> var149 = <int,String>{
  -51 : '\u{1f600}CiP',
  ...<int,String>{
    44 : '',
    -2 : 'Sc\u2665N',
    -17 : 'vK@Q',
    -9 : '#e)',
    -24 : '7Lm&'
  },
  8589934591 : '&'
};
Map<int, String>? var150 = <int,String>{
  38 : 'O',
  41 : 'g#mwEuu',
  for (int loc0 = 0;
loc0 < 9;loc0++)
  -39 : 'XddS',
  22 : 'q',
  ...<int,String>{
    46 : 'X@Hv',
    -29 : 'kh(7t'
  }
};
Map<String, bool> var151 = <String,bool>{
  'Hk2Kx\u{1f600}' : true,
  '9XA' : true,
  'cv' : false,
  'XA \u{1f600}u' : true,
  '' : true
};
Map<String, bool>? var152 = <String,bool>{
  '0Un' : true,
  'RkKgf' : true
};
Map<String, double> var153 = <String,double>{
  '4Mka' : 0.5495117839124948,
  'pGE9\u{1f600}O\u{1f600}' : 0.38840256975941057,
  '' : 0.7783714929615615,
  '(z\u{1f600}\u{1f600}W' : 0.4844130718762302,
  'EDVh' : 0.07363302689347562,
  '1!k' : 0.80842628683901
};
Map<String, double>? var154 = <String,double>{
  'K' : 0.9453807887587254
};
Map<String, int> var155 = <String,int>{
  'U' : 10,
  'jbteB\u2665' : 48,
  '7' : 10
};
Map<String, int>? var156 = <String,int>{
  '8 8eHiq' : -2,
  '+' : 31,
  'NGOwG' : 43,
  '\u{1f600})' : -63
};
Map<String, String> var157 = <String,String>{
  'gyd\u{1f600}\u2665hG' : 't-',
  'dh\u{1f600}Y' : '',
  '\u{1f600}' : '',
  'Z' : 'E)',
  'AjChXx' : '\u{1f600}07G3uv'
};
Map<String, String>? var158 = <String,String>{
  'C!Poq' : 'wt2aY',
  '\u{1f600}' : 'Xw)',
  'dv' : 'i2\u2665DTuE',
  '' : 'wkZ6a1\u2665',
  'wm@' : 'PD',
  'BoC' : 'J\u{1f600}N\u{1f600}T'
};
MapEntry<bool, bool> var159 = MapEntry<bool, bool>(false, true);
MapEntry<bool, bool>? var160 = MapEntry<bool, bool>(true, false);
MapEntry<bool, double> var161 = MapEntry<bool, double>(true, 0.5369342395125528);
MapEntry<bool, double>? var162 = MapEntry<bool, double>(false, 0.21292917188816407);
MapEntry<bool, int> var163 = MapEntry<bool, int>(true, 11);
MapEntry<bool, int>? var164 = MapEntry<bool, int>(false, 2);
MapEntry<bool, String> var165 = MapEntry<bool, String>(true, '');
MapEntry<bool, String>? var166 = new MapEntry<bool, String>(true, '@');
MapEntry<double, bool> var167 = MapEntry<double, bool>(0.5567490891029786, false);
MapEntry<double, bool>? var168 = MapEntry<double, bool>(0.39888935975929907, false);
MapEntry<double, double> var169 = MapEntry<double, double>(0.49927330322912444, 0.28054263818505154);
MapEntry<double, double>? var170 = MapEntry<double, double>(0.7985704493766742, 0.08514204889640864);
MapEntry<double, int> var171 = MapEntry<double, int>(0.3440532764911234, 18);
MapEntry<double, int>? var172 = MapEntry<double, int>(0.4555972891871459, 24);
MapEntry<double, String> var173 = MapEntry<double, String>(0.1118297648880574, '');
MapEntry<double, String>? var174 = MapEntry<double, String>(0.23681261183240387, '\u2665\u2665d');
MapEntry<int, bool> var175 = MapEntry<int, bool>(45, true);
MapEntry<int, bool>? var176 = MapEntry<int, bool>(33, true);
MapEntry<int, double> var177 = MapEntry<int, double>(2, 0.37268300876438676);
MapEntry<int, double>? var178 = MapEntry<int, double>(18, 0.6633469956760681);
MapEntry<int, int> var179 = MapEntry<int, int>(41, 22);
MapEntry<int, int>? var180 = MapEntry<int, int>(24, 5);
MapEntry<int, String> var181 = MapEntry<int, String>(35, ' xmw');
MapEntry<int, String>? var182 = MapEntry<int, String>(3, '');
MapEntry<String, bool> var183 = MapEntry<String, bool>('Ko\u2665G ', true);
MapEntry<String, bool>? var184 = MapEntry<String, bool>('', true);
MapEntry<String, double> var185 = MapEntry<String, double>('@', 0.8630126727100307);
MapEntry<String, double>? var186 = MapEntry<String, double>('-@O', 0.27667372913355526);
MapEntry<String, int> var187 = MapEntry<String, int>('F\u2665', 22);
MapEntry<String, int>? var188 = MapEntry<String, int>('0', 15);
MapEntry<String, String> var189 = MapEntry<String, String>('\u{1f600}9O', '+\u2665ZNk');
MapEntry<String, String>? var190 = MapEntry<String, String>('d\u{1f600}rt', '3');

Uint64List foo0(){
  throw var31;
}

@pragma("vm:always-consider-inlining")
@pragma("vm:entry-point")
MapEntry<int, double>? foo1(UnsupportedError par1, int par2){
  if (par2 >= 9) {
    return MapEntry<int, double>(41, 0.1438548005629131);
  }  return MapEntry<int, double>(11, 0.19335519431836368);
}

Map<String, int> foo2(Int64List? par1, bool par2, Map<double, bool>? par3, int par4){
  if (par4 >= 48) {
    return <String,int>{
      (('lp(' + ((var75).toString())) + ((ArgumentError(48, 'URH5I\u2665')).toString())) : (Float32x4.yyxy as int),
      (Uri.encodeQueryComponent('kcGD')) : (++var77)
    };
  }  try {
    {
      int loc0 = 0;
      do {
        try {
          var27 = ((Float64List(39)).sublist(((((false ? (var135[var25[22]!]! ? var149 : <int,String>{
            (Int32x4.ywxz as int) : '\u{1f600}'
          }) : var149)).isEmpty) ? (~(-1)) : var7[var77]!), -11));
          var153.forEach((loc1, loc2){
            /*
             * Multi-line
             * comment.
             */
            if ((true ? ((var77 <= var77) ? ((new StringBuffer(10)).isEmpty) : var43) : var43)) {
              var71 = FormatException('\u2665K', 37, 30);
            } else {
              var157 = <String,String>{
                'JA' : 'y',
                '\u2665+\u2665' : 'pWk\u26652',
                '5H' : '(-0\u2665\u{1f600}0',
                '' : '\u{1f600}V-Ev\u{1f600}'
              };
            }
            var9 = (var111[(var43 ? 39 : var77)]! ? var9 : Uint8List(32));
          });
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          /*
           * Multi-line
           * comment.
           */
          var44 = var44;
          for (int loc1 = 0;loc1 < 38;loc1++){
            /**
             ** Multi-line
             ** documentation comment.
             */
            var127.forEach((loc2, loc3){
              var2 = <String,String>{
                'a39k' : 'Qvs',
                '5+' : 'wR',
                '\u{1f600}i' : '',
                'eKw' : 'Yj3-7OH'
              };
            });
          }
        }
      } while (++loc0 < 22);
    }

  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (exception, stackTrace) {
((var13).add(var7[25]!));
    throw <bool,String>{
      (Float64List(44) == ((((-(var47)) <= var47) ? false : par2) ? var175 : var151)) : var85,
      par2 : ('D@A+!r&' + var157[((((var23[var147[var77]!]!).isOdd) ? var151[var85]! : par2) ? ('3rIh' * 28) : var85)]!),
      ((!((!(false)))) ? par2 : true) : '\u{1f600}5c\u2665C&R'
    };
  } finally {
    for (int loc0 = 0;loc0 < 16;loc0++){
      if (var135[(true ? (-(0.7968335329184574)) : (-(var25[(var77--)]!)))]!) {
        {
          int loc1 = 0;
          do {
            var98 = var97;
          } while (++loc1 < 38);
        }

      }
      {
        MapEntry<bool, int> loc1 = ((!(var43)) ? var163 : var163);
        var124 = var124;
      }
    }
((Uint64List.fromList(Uint16List.fromList(Uint32List(30)))).fillRange((++var77), (var77--), (-55 ?? (var78 ?? (Int32x4.xzzz as int)))));
  }
  return   foo2(((var21).sublist((~(var77)), 31)), (0.4953630487842987 < 31), <double,bool>{
    ((-((0.7601192325519159 - 0.5820073399278305))) - 0.6778225597865455) : par2,
    var45 : (false ? var135[0.4136947282478678]! : false),
    ((var145[(Int32x4.zwwz as int)]!).toDouble() as double) : true,
    ((var45).roundToDouble() as double) : true
  }, par4 + 1);
}

extension fooE0 on StackOverflowError {
  List<String>? foo0_Extension0(Expando<int> par1, MapEntry<double, bool>? par2, int par3){
    if (par3 >= 36) {
      return var102;
    }    for (int loc0 = 0;loc0 < 21;loc0++){
      var153.forEach((loc1, loc2){
        /// Single-line documentation comment.
        var33 = ((Float64x2List(47)).sublist((DateTime.april as int), var78));
      });
    }    return var102;
  }

  @pragma("vm:never-inline")
  List<String> foo0_Extension1(ConcurrentModificationError par1, Map<double, int>? par2, int par3){
    if (par3 >= 14) {
      return var101;
    }    if (false) {
      print(MapEntry<String, int>('', 32));
    }    return <String>['t68px', ((!(var111[(~((0.6005332311946698 ~/ -0)))]!)) ? 'U' : var133[(!((!((!((true & (!(false)))))))))]!)];
  }


}

extension fooE1 on Map<String, String> {
  MapEntry<int, int>? foo1_Extension0(){
    var110 = <String>{var149[(-(16))]!, var157['']!, 'C0\u2665f', var85};
    return MapEntry<int, int>(33, 7);
  }


}

extension fooE2 on ByteData {
  @pragma("vm:entry-point")
  Expando<double>? foo2_Extension0(int par1){
    if (par1 >= 40) {
      return Expando<double>('L2hYk');
    }((Int8List(26)).fillRange((0.0552925268801866 ~/ var45), (Float32x4.wxwx as int), (19 ?? (-85 ?? -19))));
    var53 = (false ? var53 : (false ? var53 : TypeError()));    return var114;
  }

  Map<bool, String>? foo2_Extension1(){
    {
      int loc0 = 0;
      do {
        throw UnimplementedError('');
      } while (++loc0 < 21);
    }

    return (((var89).movePrevious()) ? <bool,String>{
      var43 : var133[(((30).isEven) ? var43 : (var43 ? true : (false & var43)))]!
    } : (((0.5514436237715641 - var45) > 0.7878007584809689) ? (var151['g']! ? <bool,String>{
      false : var85,
      var135[0.4034531269022811]! : (Uri.decodeFull(((var181).toString()))),
      (!(true)) : var149[var77]!
    } : <bool,String>{
      false : var85
    }) : (false ? <bool,String>{
      false : var141[0.0974924464720589]!
    } : <bool,String>{
      var135[0.910597420879166]! : 'r#6k',
      var43 : var85
    })));
  }

  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
@pragma('Z\u{1f600}O\u{1f600}2ba')
  MapEntry<double, int> foo2_Extension2(Float32x4List? par1, StackOverflowError par2, int par3){
    if (par3 >= 33) {
      return MapEntry<double, int>(0.8347381254144255, 31);
    }    for (double loc0 in var25){
((var21).insert((0.027311720065373968 ~/ 0.020881335179796623), ((var78 ?? (Int32x4.wzxx as int)) ?? (-(26)))));
    }
    if ((var127[false]! ? var43 : (!(((-(var81)) < var81))))) {
      for (int loc0 = 0;loc0 < 47;loc0++){
        var151.forEach((loc1, loc2){
          {
            int loc3 = 0;
            do {
              // Single-line comment.
              {
                TypeError? loc4 = TypeError();
                var113 = Expando<double>('i\u2665A');
              }
            } while (++loc3 < 18);
          }

          var172 = MapEntry<double, int>(0.23488711547448937, 11);
        });
      }
    }    return MapEntry<double, int>(0.5010893198343573, 20);
  }


}

extension fooE3 on Exception {
  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
  Map<String, bool> foo3_Extension0(RuneIterator? par1, Endian par2){
    {
      Int64List loc0 = var21;
      var133 = <bool,String>{
        (((((var83).isCaseSensitive) ? <String>[var85, (false ? ('1&T\u2665' * 16) : ('OZJ&CQ' * 12)), var101[var115[var77]!]!] : var101) == (var43 ? Int32x4(35, 9, 39, 37) : ArgumentError(6, '6p B'))) ^ var43) : (String.fromEnvironment(var85)),
        (!((!((true ? ((false ? false : (bool.hasEnvironment(''))) ?? (!(var151[var85]!))) : var151[((false ? false : (var143[var11[-2]!]! ? (!(var95[var139[0.678115597680115]!]!)) : true)) ? 'n' : (Uri.decodeFull((var133[true]! + 'aH\u2665)\u{1f600}n'))))]!))))) : ((null).toString()),
        var151[var149[var147[9]!]!]! : 'x\u2665xrn'
      };
(((loc0 ?? var11)).add(((~((~(var77)))) >>> var77)));
    }    return <String,bool>{
      '' : ((var43 ? (!(var143[((var37).w as int)]!)) : (var7 == var73)) && (!((Duration() < var47)))),
      ((StateError('')).message) : false,
      (var111[(Int32x4.xxyy as int)]! ? '\u{1f600}8Lsi\u2665' : var117[var15[(-(20))]!]!) : (!((true ? (!(true)) : var43))),
      (var85 + var85) : true,
      ((var45).toString()) : var111[var77]!,
      var85 : (!(true)),
      ((!(false)) ? var85 : '') : ((0.24860772911879325).isNegative)
    };
  }

  @pragma("vm:entry-point")
  Set<String>? foo3_Extension1(UnimplementedError? par1, IntegerDivisionByZeroException? par2, Float32x4List par3){
    return <String>{(((var79).toString()) + var101[(var77++)]!), var141[0.34375178121706906]!};
  }

  @pragma("vm:entry-point")
  Expando<String>? foo3_Extension2(Map<double, int> par1){
    switch (var77){
      case 1015694177: {
        var56 = ((!(((((((0.7843920517272333 < 28) ? Runes('H\u2665!(Sv3') : ((var149[var21[var147[(true ? -12 : -38)]!]!]!).runes))).iterator)).moveNext()))) ? var59 : ArgumentError.value(15, 'iWgQ', 40));
        break;
      }
      case 1015694187: {
        switch (var77){
          case 2937351554: {
            print(var33);
            break;
          }
          case 2937351562: {
            return Expando<String>('H');
            break;
          }
          default: {
            /**
             ** Multi-line
             ** documentation comment.
             */
            for (Float64x2 loc0 in Float64x2List(25)){
              if (true) {
                var13 = (Int16List.fromList(var99));
                var122 ??= (true ? WeakReference<double>(0.7838955482487064) : var121);
              } else {
                var61 = IntegerDivisionByZeroException();
              }
              return Expando<String>('P2M\u2665d!P');
            }
            break;
          }
        }
        break;
      }
      default: {
        {
          int loc0 = 0;
          do {
            var65 = (((true & true) ? (bool.hasEnvironment((true ? 'soR0TK7' : ''))) : (0.44301549376612936 == <double,String>{
              ((0.9912542864684353).remainder(var145[var115[18]!]!) as double) : 'tju4y@6',
              var137[0.2673311871259426]! : var85,
              0.5187346940932015 : 'V(PH\u2665h'
            })) ? StateError('') : StateError('h'));
            if (((true && var135[((Duration() < var47) ? 0.47558614430465507 : (-(0.4691402408177554)))]!) ? (Duration() < (true ? var47 : var47)) : (!(((((var25[(true ? var77 : var77)]!).isInfinite) & false) ? (!(((Int32x4.bool(true, true, true, false)).flagZ))) : var43))))) {
              for (String loc1 in (false ? (var101 + <String>[((RuneIterator.at('', 28)).string)]) : <String>['', var85, (var43 ? ((var43 ? (var151[((0.6015597220354685).toStringAsPrecision(0))]! ? 'W' : '') : 'c\u2665p') + var85) : '\u{1f600}\u{1f600}'), ((var151[('QC)i7F' * 33)]! ? (var86 ?? ((var151[var157['F(6hxf7']!]! | var43) ? var101[-71]! : var85)) : 'maMlxI') ?? var101[47]!), var85])){
                var124 ??= WeakReference<int>(33);
                var161 = MapEntry<bool, double>(false, 0.6609547842366404);
              }
              for (int loc1 = 0;loc1 < 24;loc1++){
                var56 = ArgumentError.value(39, '-', 31);
              }
            }
          } while (++loc0 < 27);
        }

        break;
      }
    }
    {
      int loc0 = 1;
      while (--loc0 > 0){
        for (int loc1 = 0;loc1 < 36;loc1++){
          var155.forEach((loc2, loc3){
((var99).fillRange(-90, -35, 35));
          });
        }
        try {
          if ((!((false ? var43 : ((RegExp('KF#s\u2665PQ')).isCaseSensitive))))) {
            /*
             * Multi-line
             * comment.
             */
            var73 = FormatException('', 10, 43);
            for (bool loc1 in <bool>[var43, false, var95[(-(var131[(((!(false)) ? var135[var45]! : false) ? var43 : var95[4294967295]!)]!))]!]){
              // Single-line comment.
((var99).clear());
            }
          }
          {
            WeakReference<bool> loc1 = (var43 ? var119 : new WeakReference<bool>(true));
            var73 = (var43 ? FormatException('\u{1f600}gA4Pc+', 30, 5) : FormatException('uQEb', 13, 8));
            var86 = var85;
          }
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          /// Single-line documentation comment.
          var182 ??= new MapEntry<int, String>(7, 'BWBF');
        }
      }
    }    return new Expando<String>('');
  }


}

extension fooE4 on AssertionError {
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  Float64List? foo4_Extension0(Map<int, int> par1, StackOverflowError par2, Float32x4? par3){
    switch (-4){
      case 3888918671: {
        for (Float32x4 loc0 in ((true | (((true ? ((!(var143[-91]!)) ? var83 : RegExp('Mv&Kp91')) : (true ? var83 : var83))).isMultiLine)) ? ((Float32x4List(44)).sublist(((true ^ false) ? (~(var77)) : var77), (-0 ?? 46))) : Float32x4List(38))){
          {
            Map<double, double>? loc1 = var138;
            /// Single-line documentation comment.
            var103 = <bool>{(('\u{1f600}d\u2665W').endsWith('C'))};
          }
          {
            int loc1 = 8;
            while (--loc1 > 0){
              var84 = RegExp('1 7\u2665');
              throw Expando<double>('');
            }
          }
        }
        break;
      }
      case 3888918677: {
        print(new MapEntry<double, String>(0.6751306278641551, 'PT3wC'));
        break;
      }
      case 3888918683: {
        return ((var27).sublist((~(var13[(var143[(var143[(var77++)]! ? var11[-9]! : var19[(Float32x4.wwwx as int)]!)]! ? (var21[var77]! >> (true ? var147[-68]! : (Int32x4.zxyw as int))) : (var77 >> var77))]!)), ((var78 ?? (var77--)) ?? var78)));
        break;
      }
    }    return Float64List.fromList(<double>[var129[var143[(var43 ? (++var77) : 5)]!]!, (false ? var137[var45]! : var45), 0.2130342531425825, var27[(Float32x4.zyyy as int)]!]);
  }

  @pragma("vm:always-consider-inlining")
  Set<bool>? foo4_Extension1(bool? par1, Map<int, bool> par2, TypeError? par3, int par4){
    if (par4 >= 14) {
      return <bool>{(!(var151[var101[-9007199254740992]!]!)), ((RuneIterator.at('m', 37)).movePrevious()), (!(var135[(-(0.3142445757919884))]!))};
    }((<int,String>{
      for (int loc0 = 0;
loc0 < 15;loc0++)
      (Int32x4.zxxx as int) : (((var85).replaceRange(3, 27, var149[(~(var147[(~(26))]!))]!)) + var101[4]!),
      var19[9007199254740991]! : (((true ? false : false) ?? var43) ? '0)oi)(' : var101[(~((-(var99[var77]!))))]!),
      (--var77) : 't2S0F',
      if ((var43 ? par2[var115[-1]!]! : true))      (Float32x4.zyyx as int) : '8gMj'
      else       (~(var77)) : 'VANT\u{1f600}',
      if (var111[var115[(var77--)]!]!)      (Float64x2List.bytesPerElement as int) : '9'
      else       (var77++) : (var86 ?? var85),
      (var77++) : '1\u{1f600}A#'
    }).addAll((Map<int, String>.identity())));
    for (int loc0 in var17){
      throw <bool>[(((Int32x4.fromFloat32x4Bits(Float32x4.zero())).flagY) ^ (!((!((var111[var147[7]!]! ? (false & true) : (var43 ? var127[var43]! : false)))))))];
    }    return     fooE4(var51).foo4_Extension1(true, (false ? <int,bool>{
      var7[-9007199254740992]! : var95[var77]!,
      (0.8890012896317685 ~/ var81) : true,
      2147483647 : var135[(var129[false]! * -18)]!
    } : var143), TypeError(), par4 + 1);
  }

  Int32x4List? foo4_Extension2(int par1){
    if (par1 >= 11) {
      return Int32x4List(24);
    }    // Single-line comment.
    var103 = <bool>{var143[(Int32x4.xyzy as int)]!, false, (true ?? (!(true)))};    return Int32x4List(16);
  }


}

mixin class X0 {
  Int32x4 fld0_0 = Int32x4.fromFloat32x4Bits(new Float32x4(0.681350008216901, 0.05975947180453167, 0.555850819741999, 0.4386724552378378));
  WeakReference<String> fld0_1 = WeakReference<String>('33G\u2665u(c');

  Float64List? foo0_0(MapEntry<double, String> par1, int par2){
    if (par2 >= 16) {
      return Float64List.fromList(Float32List.fromList(new Float32List(22)));
    }    if ((!((!(true))))) {
      switch ((Float32x4.yzxx as int)){
        case 2523368419: {
(((var11 + Uint8List.fromList(Uint8ClampedList.fromList(Int64List.fromList(Uint32List(18)))))).clear());
          break;
        }
        case 2523368420: {
          if (true) {
            var23 = Uint64List.fromList(Uint64List(27));
            var99 = Int8List.fromList(Int16List(10));
          } else {
            // Single-line comment.
            return             foo0_0(MapEntry<double, String>(0.807475449114706, 'Jj4K3'), par2 + 1);
          }
          break;
        }
        default: {
          fld0_1 = WeakReference<String>(')acm1');
          break;
        }
      }
      {
        int loc0 = 33;
        while (--loc0 > 0){
          break;

        }
      }
    } else {
((var91).clear());
      var16 = (Uint16List.fromList((((false ? var85 : var85)).codeUnits)));
    }    return (((((11 <= (var45 % var77)) ? false : (!(false))) ? Float64List.fromList(<double>[var45]) : (false ? var27 : Float64List(25)))).sublist((var77--), -12));
  }

  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  IntegerDivisionByZeroException foo0_1(){
    {
      int loc0 = 0;
      do {
        /// Single-line documentation comment.
        {
          Uint8List? loc1 = ((((!(false)) ? (Uint8List.fromList((Int64List.fromList(new Uint32List(29)) + ((var9).sublist((Float32x4.zwzx as int), 11))))) : ((((!(var111[var77]!)) ? (Uint8List.fromList(Int8List(26))) : Uint8List.fromList(Uint16List.fromList(<int>[44])))).sublist((--var77), 22)))).sublist(var13[var13[(Float32x4.zyzx as int)]!]!, -54));
          throw ((<String>[(Uri.encodeQueryComponent((var101[var131[((!(false)) ? false : false)]!]! + var149[(++var77)]!)))] +           var69.foo0_Extension1(ConcurrentModificationError(14), var140, 0)) + (((false ?? var44) ?? (var143[var77]! ? (('9RaY').isNotEmpty) : (var43 ? var43 : var43))) ? var101 : <String>[var85, ')(O\u{1f600}w', ((var85).trimRight())]));
        }
        return IntegerDivisionByZeroException();
      } while (++loc0 < 47);
    }

    if ((!(((false && (!(true))) && ((var44 ?? (((var107).add(var139[0.7080746854090418]!)) ?? true)) ?? var43))))) {
      {
        MapEntry<bool, String> loc0 = MapEntry<bool, String>(false, '5');
        {
          Map<bool, double> loc1 = <bool,double>{
            ((var91).isEmpty) : 0.7824889290056964,
            (!(true)) : (var77 / ((((Duration() < var47) & ((var135[(exp((-(0.9435072155423145))) as double)]! ? true : ((false ? Duration() : var47) <= Duration())) || false)) ? -71 : var77) % (var43 ? 16 : (-98 ?? 0.5670543419762069)))),
            var43 : (true ? (((--var77)).floorToDouble() as double) : (-(var129[true]!))),
            false : (var43 ? ((24).floorToDouble() as double) : ((!((!(false)))) ? (((Int32x4.yyyy as int)).floorToDouble() as double) : var113[(~(11))]!))
          };
          var119 = (((var151[(('G').trimRight())]! ? (!(var43)) : var43) & false) ? WeakReference<bool>(false) : WeakReference<bool>(false));
        }
      }
    }    return IntegerDivisionByZeroException();
  }

@override
  Uint16List? call(MapEntry<bool, double>? par1, Map<bool, String>? par2, int par3){
    var30 = Float32x4List(15);    return var16;
  }

  void run() {
    /// Single-line documentation comment.
    {
      Map<bool, bool> loc0 = ((false ? var135[0.46717802507325745]! : false) ? var127 : <bool,bool>{
        false : true,
        true : true,
        true : false
      });
      print(var177);
    }
    if (false) {
      var57 = var59;
      try {
        // Single-line comment.
        var126 ??= (((RegExp('fw9YMEo')).isUnicode) ? WeakReference<String>('Q\u2665') : ((bool.parse('W')) ? WeakReference<String>('BL\u2665Pb') : WeakReference<String>('2BZCVSC')));
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        var11 = (Uint8ClampedList.fromList(var17));
        var133.forEach((loc0, loc1){
          for (int loc2 in var9){
            var20 = Uint32List.fromList(<int>[-25]);
          }
          if (var151['G']!) {
            for (String loc2 in <String>['C3oo!', '\u26651ROH\u{1f600}B', '\u{1f600}PY(0', '\u2665PlME', 'q', '4\u2665n@w']){
              var91 = StringBuffer(31);
              for (int loc3 = 0;loc3 < 45;loc3++){
                var159 = ((var127[var143[(var77++)]!]! && var95[5]!) ? var159 : var159);
              }
            }
          } else {
            var33 = Float64x2List(47);
            var154 = <String,double>{
              'f#in\u{1f600}' : 0.6298560972574536
            };
          }
        });
      } finally {
        throw <int,double>{
          -42 : 0.12714886486211407,
          24 : 0.7807373384433195,
          -28 : 0.3677136673416944,
          22 : 0.3255220887597693,
          13 : 0.4906139232536887
        };
      }
    }
  }
}

extension XE0 on X0 {
  ArgumentError foo0_Extension0(){
    if (false) {
      {
        int loc0 = 0;
        do {
          var157 = <String,String>{
            var85 : (var95[var77]! ? '' : var149[4294967295]!),
            ((var127[(Duration() == IntegerDivisionByZeroException())]! ? false : ((((var31[15]!).shuffle((--var77)))).flagX)) ? (String.fromEnvironment(var141[0.8493708208637009]!)) : var85) : (var86 ?? (var43 ? ((var181).toString()) : 'L6')),
            var101[loc0]! : (('b+' ?? (var86 ?? (var85 + ('\u{1f600}8S-9' + var141[(var46 ?? var137[var45]!)]!)))) * 9),
            var141[var45]! : ('\u{1f600}aV\u{1f600}E' + var149[var139[0.7985956271153358]!]!),
            ((!(true)) ? var133[var143[var23[-36]!]!]! : var117[-16]!) : var85,
            ((((!(true)) ? (var135[0.31445950729841543]! ? (var11[1]! & (~((-(var15[var155['ihQTpN ']!]!))))) : (var77++)) : (-(20)))).toString()) : var85
          };
          var6 = new ByteData(27);
        } while (++loc0 < 20);
      }

      {
        MapEntry<double, bool>? loc0 = new MapEntry<double, bool>(0.16057613733847476, true);
        // Single-line comment.
        var135.forEach((loc1, loc2){
          {
            MapEntry<bool, int>? loc3 = var164;
            var180 ??= MapEntry<int, int>(21, 48);
          }
          var57 = RangeError.range(38, 39, 26, '', 'g#wR');
        });
      }
    }    return RangeError.index(39, 32, 'sng', '7', 0);
  }

  @pragma("vm:always-consider-inlining")
  Set<bool> foo0_Extension1(IntegerDivisionByZeroException? par1, Map<double, bool>? par2) => (true ? <bool>{false, (var43 ? var43 : var127[(var151['Rf']! ? (('GCZ9yCA').endsWith(var85)) : var43)]!), (!(var43)), (((var127[var135[0.3952799251609397]!]! ? var43 : true) ? ((<int,String>{
    var77 : var85
  }).isEmpty) : false) | false), true} : <bool>{(((true ? var135[(var129[true]! * var77)]! : var111[var23[(var77 >> -30)]!]!) ^ var135[0.16203169133268747]!) | (var127[var43]! ? (Duration() > (-(Duration()))) : ((0.23748170983368955).isNaN))), (!((!(var43)))), var143[var77]!});

  MapEntry<double, double>? foo0_Extension2(int par1){
    if (par1 >= 31) {
      return MapEntry<double, double>(0.8075287983973277, 0.31831919314952806);
    }    {
      int loc0 = 0;
      do {
        {
          int loc1 = 0;
          do {
            var77 ~/= (-(0.6806587940716585));
            var25 = Float32List(33);
          } while (++loc1 < 22);
        }

      } while (++loc0 < 39);
    }
    return     foo0_Extension2(par1 + 1);
  }


}

class X1 with X0 {
  Set<int>? fld1_0 = <int>{46, 11,   if (true)-37
  else 49, 4,   ...<int>{-67, -99, 7, 29}, -55};
  Map<double, bool> fld1_1 = <double,bool>{
    0.9688313928750854 : false,
    0.6949620008671937 : true,
    0.6371417273100978 : false
  };
  Exception? fld1_2 = Exception(18);

  @pragma("vm:prefer-inline")
  MapEntry<double, double>? foo0_Extension2(int par1){
    if (par1 >= 28) {
      return MapEntry<double, double>(0.19771034109080565, 0.11035385702074396);
    }    {
      int loc0 = 0;
      do {
        var143.forEach((loc1, loc2){
          throw           foo0_1();
        });
        return var170;
      } while (++loc0 < 22);
    }

    var121 = (true ? WeakReference<double>(0.28704603755386315) : WeakReference<double>(0.8924511601375745));    return MapEntry<double, double>(0.1352901854285109, 0.9898350850279016);
  }

  @pragma("vm:never-inline")
  Uint64List foo1_0(int par1){
    if (par1 >= 43) {
      return ((var43 ? true : (var44 ?? ((((<int,String>{
        var77 : var85
      }).isNotEmpty) ?? true) ? (!(true)) : var43))) ? Uint64List.fromList(new Uint16List(35)) : Uint64List.fromList(Uint32List(23)));
    }    for (double loc0 in <double>[0.225185958571969, (-((-((true ? 0.4520425018617442 : (((RegExp('')).isUnicode) ? 0.141323099916009 : var129[var43]!)))))), ((((false ? false : (true || (var43 ? var43 : (false ? var43 : var135[((-(0.9459071479234425)) / 0.5475809979095223)]!)))) ? (-(Float64x2(0.325726979440114, 0.2880662810985277))) : Float64x2.splat(0.46268963390295526))).y as double)]){
      /// Single-line documentation comment.
      {
        int loc1 = 7;
        while (--loc1 > 0){
          if (((var91).isEmpty)) {
            var62 ??= UnimplementedError('ICQVBrc');
            if (true) {
              var12 = Uint8ClampedList.fromList(Int32List.fromList(Int8List.fromList(<int>[loc1])));
              {
                int loc2 = 23;
                while (--loc2 > 0){
                  var117 = Expando<String>('\u2665Mr7m\u{1f600})');
                }
              }
            }
          } else {
            var184 = ((((false ? false : false) ? fld1_1[loc0]! : (var151['9e4']! ? false : var43)) ? var127[false]! : (var127[(!((!(false))))]! ? false : (!(var95[34]!)))) ? MapEntry<String, bool>('\u{1f600}9AkTm', false) : MapEntry<String, bool>('WJK@J', true));
            print(Uint32List(38));
          }
          var178 ??= MapEntry<int, double>(9, 0.010044070355819557);
        }
      }
    }
    if (var135[(((-(0.5844113257732866))).ceilToDouble() as double)]!) {
      /**
       ** Multi-line
       ** documentation comment.
       */
      var0 = new MapEntry<double, bool>(0.7207986753850661, true);
    } else {
      for (int loc0 = 0;loc0 < 42;loc0++){
        // Single-line comment.
        for (Float64x2 loc1 in var33){
          var13 = Int16List(34);
          try {
            var87 = new Runes('8#2');
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            print(RangeError.range(0.23706777821890856, 20, 9, 'O@h', 'h!P!YhC'));
          } finally {
            var30 = Float32x4List(27);
            return Uint64List(13);
          }
        }
        for (double loc1 in var25){
          for (Int32x4 loc2 in Int32x4List(39)){
            break;

          }
        }
      }
      throw ArgumentError.notNull('M\u2665XP');
    }    return     foo1_0(par1 + 1);
  }

  Uint8List foo1_1(int par1){
    if (par1 >= 16) {
      return var9;
    }    switch ((Int32x4.wxyy as int)){
      case 2930916942: {
        return Uint8List(0);
        break;
      }
      case 2930916945: {
        if ((!(false))) {
          var59 = IndexError.withLength(47, 20);
        } else {
          /// Single-line documentation comment.
          var83 = var83;
        }
        break;
      }
      case 2930916948: {
((<int,String>{
          var77 : (var86 ?? var141[(var43 ? 0.5337366300824388 : var129[false]!)]!)
        }).addAll((Map<int, String>.unmodifiable(<int,String>{
          (~(var77)) : 'u\u{1f600}',
          13 : var85,
          34 : '\u{1f600}0B'
        }))));
        break;
      }
    }    return Uint8List.fromList(Int64List.fromList(Int8List.fromList(Uint32List.fromList(Uint32List.fromList(Uint16List.fromList(Uint16List.fromList(Uint8List(20))))))));
  }

@override
  @pragma("vm:prefer-inline")
@pragma('l3\u2665')
  Uint16List? call(MapEntry<bool, double>? par1, Map<bool, String>? par2, int par3){
    switch ((-6 >>> (Float32x4.zyyy as int))){
      case 2207813937: {
        for (int loc0 = 0;loc0 < 47;loc0++){
          var47 *= (-(0.2220555405428113));
          var183 = MapEntry<String, bool>('55X5n\u2665P', true);
        }
        break;
      }
      case 2207813938: {
        {
          int loc0 = 0;
          do {
            var97 = var25;
            var89 = var89;
          } while (++loc0 < 32);
        }

        break;
      }
      default: {
        throw var113;
        break;
      }
    }
    {
      MapEntry<double, double>? loc0 = var170;
      var8 = Int8List(23);
      return Uint16List.fromList(Int8List.fromList(Int64List.fromList(Int32List(36))));
    }    return Uint16List(14);
  }

  void run() {
    super.run();
    if (true) {
      for (int loc0 in var9){
        for (int loc1 = 0;loc1 < 5;loc1++){
          var76 = var75;
          var107 = var107;
        }
      }
      try {
        print(<bool>{true, true});
        var110 =         var73.foo3_Extension1((var43 ? UnimplementedError('LV\u{1f600}c') : var64), IntegerDivisionByZeroException(), ((var29).sublist((var77--), -99)));
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        try {
          var17 = Int32List.fromList(Int64List(45));
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var90 ??= var90;
          // Single-line comment.
          switch ((-(((((RegExp('hI\u2665\u2665s9')).isMultiLine) ? true : ((var43 && fld1_1[(-(var45))]!) | var127[false]!)) ? (((fld1_1[(-(0.46441097446041213))]! ? false : (true ? true : var43)) ? true : var43) ? (var95[var9[-80]!]! ? ((-(-1)) & (var77 ~/ var77)) : -4294967296) : (var43 ? var77 : var21[6]!)) : (-(var131[var43]!)))))){
            case 3605470204: {
              var64 = UnimplementedError('yi');
              break;
            }
            case 3605470209: {
              var147 = var147;
              break;
            }
            default: {
              var31 = Int32x4List(9);
              break;
            }
          }
        } finally {
          var36 = (-(((var29[var11[42]!]!).shuffle((--var77)))));
        }
      } finally {
        var106 = var105;
        /**
         ** Multi-line
         ** documentation comment.
         */
        var122 ??= WeakReference<double>(0.6758123374230011);
      }
    }
  }
}

extension XE1 on X1 {
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  double? foo1_Extension0(Map<String, String> par1, StackOverflowError par2, MapEntry<double, int> par3) => 0.7668815693189825;

  WeakReference<String> foo1_Extension1(Int16List? par1){
    if ((!((-52 > (-(0.6101962560131552)))))) {
      {
        int loc0 = 0;
        do {
          for (double loc1 in var25){
            return ((!(true)) ? WeakReference<String>('KS') : WeakReference<String>('kA4'));
          }
        } while (++loc0 < 5);
      }

      var145 = <int,double>{
        (28 ^ var23[var139[0.5205082206446323]!]!) : (-((var46 ?? 0.6045919023199795))),
        (var77--) : (var43 ? ((!(false)) ? (var45 - 0.0598463599450304) : (var151[var157[var85]!]! ? var27[-24]! : (sqrt(0.436139736888177) as double))) : <int,double>{
          (--var77) : 0.1898825627387435,
          var19[(~(var77))]! : (((-((var43 ? var25[var23[(26 >>> var77)]!]! : var27[-22]!))) * var81) + -83)
        }[(true ? -64 : (Float32x4.wzyy as int))]!),
        (~((--var77))) : (var127[true]! ? (log10e as double) : var45),
        (-((Float32x4.zyxw as int))) : (ln2 as double),
        (--var77) : (-(((true ? var45 : ((!((!((!((!(false)))))))) ? (var127[(!(true))]! ? ((0.8193448779944856 - var77) * 20) : 0.49289565272249247) : 0.2315856516153687)) * var77)))
      };
    } else {
      fld1_1.forEach((loc0, loc1){
        var34 = Float64x2List(7);
      });
    }
    {
      int loc0 = 0;
      do {
        // Single-line comment.
        {
          int loc1 = 33;
          while (--loc1 > 0){
            var156 = <String,int>{
              (var43 ? (base64UrlEncode(var23)) : ('f6hDh' ?? 'Cs&')) : (Float32x4.yxxy as int),
              '' : (++var77),
              (var127[(var45 >= 32)]! ? (((var143[(-((~(var7[6442450944]!))))]! ? (var15[(false ? 35 : 19)]! >> var15[loc0]!) : 0)).toRadixString((var95[(Float32x4.yzwx as int)]! ? var115[(-(var77))]! : (--var77)))) : (var111[var77]! ? 'IPKx\u{1f600}B' : 'DBTBc ')) : ((--var77) ^ var77),
              ((bool.hasEnvironment(((IntegerDivisionByZeroException()).toString()))) ? (((Int32x4.bool(false, true, true, false)).flagW) ? var117[(++var77)]! : ((('-fPa').trimRight()) + ((var44 ?? ((0.7773781378818965).isFinite)) ? 'z@' : 'X#'))) : (('' ?? '41') ?? var85)) : (Int32x4.wzyy as int)
            };
          }
        }
      } while (++loc0 < 9);
    }
    return var125;
  }


}

class X2 extends X0 {
  MapEntry<bool, int>? fld2_0 = new MapEntry<bool, int>(true, 48);
  bool? fld2_1 = false;
  RuneIterator? fld2_2 = RuneIterator('bnsAC7');
  WeakReference<String> fld2_3 = WeakReference<String>('RLHzG');

  MapEntry<double, double>? foo0_Extension2(int par1){
    if (par1 >= 0) {
      return new MapEntry<double, double>(0.7147582919589001, 0.7335836803276407);
    }    print(MapEntry<bool, int>(false, 40));
    for (int loc0 = 0;loc0 < 10;loc0++){
      {
        int loc1 = 0;
        do {
          /**
           ** Multi-line
           ** documentation comment.
           */
          var61 = UnsupportedError('Hs0KNxZ');
        } while (++loc1 < 19);
      }

    }    return var170;
  }

  Float32List foo2_0(Expando<String> par1, Symbol par2, Expando<int>? par3){
    for (int loc0 = 0;loc0 < 19;loc0++){
      {
        int loc1 = 24;
        while (--loc1 > 0){
          break;

        }
      }
    }
    {
      int loc0 = 15;
      while (--loc0 > 0){
        break;

      }
    }    return var25;
  }

  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
  int? foo2_1(MapEntry<String, int> par1, Error par2, int par3){
    if (par3 >= 23) {
      return (true ? 20 : var78);
    }    try {
      var62 ??= var75;
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      print(Float32List(24));
    }
    try {
((var11).fillRange(((0.24084132301485617 ~/ -79) | -14), (Float32x4.zzzz as int), ((!((!(true)))) ? var78 : var78)));
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      {
        int loc0 = 0;
        do {
          // Single-line comment.
          var135.forEach((loc1, loc2){
            print(Expando<String>('N'));
            var78 = var11[(~(var17[var77]!))]!;
          });
          {
            int loc1 = 13;
            while (--loc1 > 0){
              throw 'bZV\u2665\u2665';
            }
          }
        } while (++loc0 < 7);
      }

    }    return var78;
  }

@override
  @pragma("vm:entry-point")
@pragma('uPEMnz')
  Uint16List? call(MapEntry<bool, double>? par1, Map<bool, String>? par2, int par3){
    if (par3 >= 2) {
      return (var43 ? var16 : ((Uint16List(35)).sublist(-37, (var78 ?? -66))));
    }    {
      int loc0 = 4;
      while (--loc0 > 0){
        /*
         * Multi-line
         * comment.
         */
        print(Int64List.fromList(Int8List(44)));
        {
          int loc1 = 0;
          do {
            var179 = var179;
          } while (++loc1 < 36);
        }

      }
    }    return var16;
  }

  void run() {
    super.run();
    for (int loc0 in Uint32List(19)){
      {
        MapEntry<bool, String>? loc1 = var166;
        return;

      }
    }
    {
      int loc0 = 22;
      while (--loc0 > 0){
        try {
          {
            int loc1 = 0;
            do {
              /**
               ** Multi-line
               ** documentation comment.
               */
              var122 = null;
            } while (++loc1 < 7);
          }

        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          print(MapEntry<double, bool>(0.5294449711107476, false));
        } finally {
          break;

        }
      }
    }
  }
}

extension XE2 on X2 {
  @pragma("vm:never-inline")
  Error? foo2_Extension0(String? par1, StringBuffer par2, Runes par3, int par4){
    if (par4 >= 17) {
      return RangeError.range(2, 40, 0, 'WEbkl+', 'ES');
    }    /*
     * Multi-line
     * comment.
     */
    if (var135[0.26028479483202993]!) {
      try {
        var142 = var141;
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        {
          int loc0 = 40;
          while (--loc0 > 0){
            if ((var44 ?? ((var95[43]! ? ((var91).isNotEmpty) : true) && var43))) {
              for (int loc1 = 0;loc1 < 28;loc1++){
                var178 = MapEntry<int, double>(24, 0.5910595813673223);
                var46 ??= (true ? (((!(var43)) ? true : false) ? 0.45353298917266927 : ((((new Float32x4(0.8815221567698273, 0.1810274912975126, 0.046372629499146334, 0.3831517609816776)).x as double) + var45) * -22)) : (-((tan(0.17053148292214626) as double))));
              }
            } else {
              if (((((((!((var43 ? false : true))) ? var43 : var43) & (false ? var127[var43]! : var143[var19[47]!]!)) ? ((((var111[var147[var147[loc0]!]!]! ? var77 : 42) >>> var77)).isEven) : (var151[var117[(var135[0.1106168241222466]! ? (-(var115[-91]!)) : (-(2147483648)))]!]! ? var143[var77]! : var43)) ? var157['y']! : (((StateError('')).toString()) * 25)) == (var151[var117[3]!]! ? (false ? var77 : MapEntry<String, bool>('I\u{1f600}adYWB', true)) : Uint8List(28)))) {
                var78 = var78;
                throw -83;
              }
              var37 += (true ? ((Int32x4.fromFloat32x4Bits(Float32x4(0.3358881925476952, 0.8261347007928492, 0.58256079941437, 0.1848207928998925))).withFlagY(var43)) : ((((((((RuneIterator.at('EZ @-', 40)).currentAsString) ?? var157[var85]!)).padLeft(40, ''))).isEmpty) ? (var31[-22]! | Int32x4.fromFloat32x4Bits(Float32x4.splat(0.02831064792374538))) : ((((var43 ? Int32x4.bool(true, true, true, true) : (true ? var37 : (((((!((Duration() < Duration()))) ? ((var151['oOU5Go']! ^ (var135[(((-(0.861363317778533))).ceilToDouble() as double)]! ? var43 : true)) ? var91 : var91) : StringBuffer(4))).isNotEmpty) ? (new Int32x4(1, 16, 31, 6) | Int32x4(2, 15, 4, 35)) : var37)))).withZ(0)) ?? (var38 ?? new Int32x4(42, 31, 31, 6)))));
            }
          }
        }
        var78 = (++var77);
      }
    }    return var61;
  }

  @pragma("vm:entry-point")
  MapEntry<bool, double>? foo2_Extension1(int par1){
    if (par1 >= 21) {
      return MapEntry<bool, double>(true, 0.6626091467977194);
    }    var73 = var73;    return var162;
  }


}

main() {
  try {
    foo0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1((true ? var61 : UnimplementedError('&')), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    foo2(null, (('\u2665').isNotEmpty), <double,bool>{
      0.4379461289527288 : true,
      0.11551032647411308 : true
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo2() throws');
  }
  try {
    var69.foo0_Extension0((var95[var15[(Float32x4.yxwx as int)]!]! ? Expando<int>('2DEX') : var115), MapEntry<double, bool>(0.8184089536633158, true), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var69.foo0_Extension0() throws');
  }
  try {
    fooE0(var69).foo0_Extension1(var67, var140, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var69).foo0_Extension1() throws');
  }
  try {
    (var157).foo1_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var157).foo1_Extension0() throws');
  }
  try {
    (var5).foo2_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var5).foo2_Extension0() throws');
  }
  try {
    var5.foo2_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var5.foo2_Extension1() throws');
  }
  try {
    (var5).foo2_Extension2(Float32x4List(1), var69, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var5).foo2_Extension2() throws');
  }
  try {
    var75.foo3_Extension0(RuneIterator.at('pU+vOL', 43), (Endian.big));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var75.foo3_Extension0() throws');
  }
  try {
    var73.foo3_Extension1(UnimplementedError('tE1'), IntegerDivisionByZeroException(), var29);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var73.foo3_Extension1() throws');
  }
  try {
    var73.foo3_Extension2(var139);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var73.foo3_Extension2() throws');
  }
  try {
    var51.foo4_Extension0(var147, var69, var36);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var51.foo4_Extension0() throws');
  }
  try {
    fooE4(var51).foo4_Extension1(true, <int,bool>{
      41 : true,
      48 : true,
      -3 : false
    }, TypeError(), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var51).foo4_Extension1() throws');
  }
  try {
    var51.foo4_Extension2(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var51.foo4_Extension2() throws');
  }

  try {
    X0().foo0_0(var173, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0().foo0_1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_1 throws');
  }
  try {
    X0()(MapEntry<bool, double>(false, 0.43219069275112487), var134, ((var43 || (Duration() >= var47)) ? ((var77++) << ((var151[var85]! | (!(true))) ? var19[(Int32x4.wwyw as int)]! : var13[-40]!)) : (Float32x4.wwzz as int)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    X0().foo0_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension0 throws');
  }
  try {
    X0().foo0_Extension1(new IntegerDivisionByZeroException(), <double,bool>{
      0.8584527484778027 : false,
      0.620979121237904 : false,
      0.041568459289585635 : false
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension1 throws');
  }
  try {
    X0().foo0_Extension2(0);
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
    X1().foo1_1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_1 throws');
  }
  try {
    X1()(var162, <bool,String>{
      false : 'cy\u26651\u{1f600}\u2665',
      true : 'IPP(g',
      true : 'E'
    }, 4294967295);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    X1().foo1_Extension0(<String,String>{
      'McRu#!' : 'v\u2665'
    }, var69, var171);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension0 throws');
  }
  try {
    (X1()).foo1_Extension1((Int16List.fromList(Uint16List.fromList(Uint16List(42)))));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X1()).foo1_Extension1 throws');
  }
  try {
    X0().foo0_0(MapEntry<double, String>(0.9718429951184268, '!Qx\u{1f600}3+'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X2().foo2_0(Expando<String>(''), var93, Expando<int>(''));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_0 throws');
  }
  try {
    X2().foo2_1(MapEntry<String, int>('DvVat', 18), var61, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_1 throws');
  }
  try {
    X2()(var162, var134, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2() throws');
  }
  try {
    XE2(X2()).foo2_Extension0(var86, var91, ((var149[1]!).runes), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE2(X2()).foo2_Extension0 throws');
  }
  try {
    XE2(X2()).foo2_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE2(X2()).foo2_Extension1 throws');
  }
  try {
    X0().foo0_0(var173, 0);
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