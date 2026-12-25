// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 195 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Expando<bool> var0 = Expando<bool>('r\u2665');
Endian var1 = (Endian.host);
Endian? var2 = (Endian.host);
ByteData var3 = new ByteData(31);
ByteData? var4 = ByteData(28);
Int8List var5 = Int8List(17);
Int8List? var6 = Int8List(42);
Uint8List var7 = Uint8List(10);
Uint8List? var8 = Uint8List(18);
Uint8ClampedList var9 = Uint8ClampedList.fromList(Uint8List.fromList(Uint8ClampedList.fromList(Int16List.fromList(Int64List.fromList(Uint8ClampedList.fromList(Uint8List(16)))))));
Uint8ClampedList? var10 = Uint8ClampedList.fromList(Int16List(14));
Int16List var11 = Int16List.fromList(Int8List(24));
Int16List? var12 = Int16List(20);
Uint16List var13 = Uint16List.fromList(Uint16List(16));
Uint16List? var14 = Uint16List.fromList(Uint64List(49));
Int32List var15 = Int32List(7);
Int32List? var16 = Int32List.fromList(Uint16List.fromList(Int32List(23)));
Uint32List var17 = Uint32List.fromList(Uint64List(33));
Uint32List? var18 = new Uint32List(24);
Int64List var19 = new Int64List(39);
Int64List? var20 = Int64List.fromList(Uint16List.fromList(Uint8ClampedList.fromList(new Int8List(23))));
Uint64List var21 = Uint64List.fromList(Uint8ClampedList(3));
Uint64List? var22 = Uint64List.fromList(Uint64List.fromList(Uint8List.fromList(Uint64List.fromList(Int8List.fromList(Uint16List(8))))));
Float32List var23 = Float32List(8);
Float32List? var24 = Float32List(5);
Float64List var25 = Float64List(43);
Float64List? var26 = Float64List(36);
Float32x4List var27 = Float32x4List(18);
Float32x4List? var28 = Float32x4List(42);
Int32x4List var29 = new Int32x4List(19);
Int32x4List? var30 = Int32x4List(15);
Float64x2List var31 = Float64x2List(42);
Float64x2List? var32 = Float64x2List(19);
Float32x4 var33 = Float32x4.fromFloat64x2(new Float64x2(0.36748291390331644, 0.03845113858543947));
Float32x4? var34 = Float32x4(0.36500524128120737, 0.9740121102497798, 0.8001419850791863, 0.5555825345171747);
Int32x4 var35 = Int32x4(30, 24, 18, 6);
Int32x4? var36 = Int32x4.fromFloat32x4Bits(Float32x4(0.22240640950364432, 0.2788284762133857, 0.32616561113401354, 0.571291813006195));
Float64x2 var37 = Float64x2.splat(0.17508841217087412);
Float64x2? var38 = Float64x2.splat(0.45600274480176317);
Deprecated var39 = Deprecated('+tY');
Deprecated? var40 = new Deprecated('V\u{1f600}3x\u{1f600}');
bool var41 = false;
bool? var42 = null;
double var43 = 0.4312616910583216;
double? var44 = 0.7860162228274433;
Duration var45 = Duration();
Duration? var46 = new Duration();
Error var47 = Error();
Error? var48 = Error();
AssertionError var49 = AssertionError(12);
AssertionError? var50 = AssertionError(28);
TypeError var51 = TypeError();
TypeError? var52 = TypeError();
ArgumentError var53 = ArgumentError.value(13, '5T+f', 22);
ArgumentError? var54 = ArgumentError(4, 'IVj');
RangeError var55 = RangeError(47);
RangeError? var56 = RangeError.value(0.11798098661773715, 'F549', '4');
IndexError var57 = IndexError(45, 47, 'lo\u26654\u26652+', '(J', 13);
IndexError? var58 = IndexError(8, 48, '\u2665\u2665u\u2665', 'dQa-', 45);
UnsupportedError var59 = UnsupportedError('bhJJtWx');
UnsupportedError? var60 = UnsupportedError('\u{1f600}A\u{1f600}e t7');
UnimplementedError var61 = UnimplementedError('');
UnimplementedError? var62 = UnimplementedError('NHmaS');
StateError var63 = StateError('!NY');
StateError? var64 = StateError('\u{1f600}');
ConcurrentModificationError var65 = ConcurrentModificationError(38);
ConcurrentModificationError? var66 = ConcurrentModificationError(4);
StackOverflowError var67 = StackOverflowError();
StackOverflowError? var68 = StackOverflowError();
Exception var69 = Exception(45);
Exception? var70 = Exception(10);
FormatException var71 = FormatException('5)5T4sy', 31, 49);
FormatException? var72 = new FormatException('', 14, 32);
IntegerDivisionByZeroException var73 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var74 = IntegerDivisionByZeroException();
int var75 = 7;
int? var76 = 1;
Null var77 = null;
Null? var78 = null;
num var79 = -0;
num? var80 = -94;
RegExp var81 = RegExp('\u{1f600}\u26654yd');
RegExp? var82 = RegExp('An');
String var83 = '1';
String? var84 = '';
Runes var85 = Runes('OMN@sh(');
Runes? var86 = Runes('hB');
RuneIterator var87 = RuneIterator('CU!UxL');
RuneIterator? var88 = RuneIterator.at('6SW9tJ', 42);
StringBuffer var89 = StringBuffer(27);
StringBuffer? var90 = StringBuffer(26);
Symbol var91 = Symbol('!QihE');
Symbol? var92 = Symbol(' QHx');
List<bool> var93 = <bool>[false];
List<bool>? var94 = <bool>[false, false, false];
List<double> var95 = Float32List.fromList(<double>[0.0037457553686772727, 0.7860079909279366, 0.04220461293753619, 0.8778087651975143]);
List<double>? var96 = Float32List(38);
List<int> var97 = Int16List(9);
List<int>? var98 = Uint64List.fromList(Uint8ClampedList.fromList(new Int8List(36)));
List<String> var99 = <String>['uJ', 'S5qhC8'];
List<String>? var100 = <String>['', 'PTlb2', 'EET6 )l'];
Set<bool> var101 = <bool>{true, false, false, false, true, true};
Set<bool>? var102 = <bool>{true};
Set<double> var103 = <double>{0.37000721893927224, 0.8172398116361531, 0.5313173796133542, 0.3749500062954073, 0.6655025040696421, 0.7441382184163029};
Set<double>? var104 = <double>{0.4114382341998932, 0.027955034459986705, 0.46340342743591745, 0.4291601645619014, 0.5013274031711811};
Set<int> var105 = <int>{31, 31, if (true)5
else 6442450944};
Set<int>? var106 = <int>{...<int>{-92, -25, 7}};
Set<String> var107 = <String>{'W'};
Set<String>? var108 = <String>{'!kN 7B', 'Rkl', '5Lx'};
Expando<bool> var109 = Expando<bool>('\u{1f600}(4');
Expando<bool>? var110 = Expando<bool>('daqZPt');
Expando<double> var111 = new Expando<double>('O\u{1f600}o)JE');
Expando<double>? var112 = Expando<double>('w#ev');
Expando<int> var113 = Expando<int>('xo8qzmF');
Expando<int>? var114 = Expando<int>('Aka)');
Expando<String> var115 = Expando<String>('&');
Expando<String>? var116 = Expando<String>('6');
WeakReference<bool> var117 = WeakReference<bool>(true);
WeakReference<bool>? var118 = WeakReference<bool>(false);
WeakReference<double> var119 = WeakReference<double>(0.4265569040838314);
WeakReference<double>? var120 = WeakReference<double>(0.6012200161624943);
WeakReference<int> var121 = new WeakReference<int>(11);
WeakReference<int>? var122 = WeakReference<int>(4);
WeakReference<String> var123 = WeakReference<String>('hs 86');
WeakReference<String>? var124 = WeakReference<String>('l(#g\u2665f');
Map<bool, bool> var125 = <bool,bool>{
  true : false,
  false : true,
  false : false,
  true : true
};
Map<bool, bool>? var126 = <bool,bool>{
  false : true,
  true : true,
  true : false,
  false : false,
  false : true,
  false : false
};
Map<bool, double> var127 = <bool,double>{
  true : 0.9644148308225523
};
Map<bool, double>? var128 = <bool,double>{
  false : 0.9498486832318578,
  false : 0.14488439200658776
};
Map<bool, int> var129 = <bool,int>{
  false : -49,
  true : 41,
  true : 6442450945,
  true : 11,
  false : 16
};
Map<bool, int>? var130 = <bool,int>{
  false : -83,
  true : 26
};
Map<bool, String> var131 = <bool,String>{
  false : 'rt-)M (',
  false : '',
  true : ' eALfKi',
  false : '',
  false : '2\u{1f600}h3',
  false : '1a 9'
};
Map<bool, String>? var132 = <bool,String>{
  false : '#N',
  false : '5!)',
  true : '!Id\u2665'
};
Map<double, bool> var133 = <double,bool>{
  0.8746313109837913 : false,
  0.48521141782037736 : false
};
Map<double, bool>? var134 = <double,bool>{
  0.4080155441064397 : true,
  0.2987737527246892 : true,
  0.9442694906024603 : true,
  0.4657100671217753 : false
};
Map<double, double> var135 = <double,double>{
  0.7261587128220303 : 0.22964157852754652,
  0.10950144141512141 : 0.2041754965877982,
  0.12814724481206707 : 0.5357188995139073
};
Map<double, double>? var136 = <double,double>{
  0.863175566448581 : 0.7749702606745764,
  0.10668760524603937 : 0.5789894665349296,
  0.3183291791843075 : 0.8079336730918293
};
Map<double, int> var137 = <double,int>{
  0.30130395054932535 : 20,
  0.2930590906538967 : 17,
  0.8073209013277363 : 29
};
Map<double, int>? var138 = <double,int>{
  0.26177008626206166 : 43
};
Map<double, String> var139 = <double,String>{
  0.6215874352837834 : '2\u2665uPs4',
  0.4782729226000868 : 'z\u2665',
  0.7662262273894881 : 'Lu'
};
Map<double, String>? var140 = null;
Map<int, bool> var141 = <int,bool>{
  -89 : true,
  37 : true
};
Map<int, bool>? var142 = <int,bool>{
  -32 : false,
  49 : true,
  12 : true,
  -98 : false,
  -52 : true
};
Map<int, double> var143 = <int,double>{
  39 : 0.8922074333456086,
  -91 : 0.13872739617450214
};
Map<int, double>? var144 = <int,double>{
  -71 : 0.651491036052569
};
Map<int, int> var145 = <int,int>{
  48 : 30,
  24 : 43,
  41 : 47,
  -43 : -42,
  5 : 13,
  -9 : -54
};
Map<int, int>? var146 = <int,int>{
  32 : 15
};
Map<int, String> var147 = <int,String>{
  ...<int,String>{
    41 : ''
  },
  if (false)  49 : '\u2665\u2665I',
  -2147483649 : 'a',
  if (false)  -52 : ''
  else   22 : ''
};
Map<int, String>? var148 = null;
Map<String, bool> var149 = <String,bool>{
  'tLae' : true,
  'qy)MYY' : false,
  '2' : false,
  '6\u{1f600}FWT' : true,
  'u61v\u{1f600}E' : true
};
Map<String, bool>? var150 = <String,bool>{
  'r)aYR\u2665' : true,
  '\u2665eM-' : false,
  'FM\u{1f600}0' : true,
  'H' : false,
  '2g3gM\u{1f600}G' : false
};
Map<String, double> var151 = <String,double>{
  'KsAc' : 0.28273629319925164,
  'f\u2665' : 0.43289142043757234
};
Map<String, double>? var152 = <String,double>{
  '\u{1f600}hB53Pm' : 0.7602467006291804,
  '\u{1f600}QYwMn' : 0.6285295111107694,
  'v' : 0.2540910456628388
};
Map<String, int> var153 = <String,int>{
  'rk' : 4294967297,
  '5\u{1f600}' : -15,
  'H+deIB' : -47,
  'u73A' : 6442450944,
  '' : -63
};
Map<String, int>? var154 = <String,int>{
  'r8\u{1f600}e@4' : -2147483648,
  '(A' : 23,
  'UH!' : -53
};
Map<String, String> var155 = <String,String>{
  'Z-mASQ\u2665' : 'biFNTQ',
  'rm3Q' : 'rk1',
  's()0K' : 'mP1RC',
  'A' : 't\u{1f600}q\u{1f600}W',
  'Mhr\u266542m' : 'Mb'
};
Map<String, String>? var156 = <String,String>{
  'w)y(4' : '-7244',
  'S)82TF' : 'B\u{1f600}mr+'
};
MapEntry<bool, bool> var157 = new MapEntry<bool, bool>(true, true);
MapEntry<bool, bool>? var158 = MapEntry<bool, bool>(true, false);
MapEntry<bool, double> var159 = MapEntry<bool, double>(true, 0.7426380926589222);
MapEntry<bool, double>? var160 = MapEntry<bool, double>(true, 0.8766234321237337);
MapEntry<bool, int> var161 = MapEntry<bool, int>(true, 28);
MapEntry<bool, int>? var162 = MapEntry<bool, int>(false, 32);
MapEntry<bool, String> var163 = MapEntry<bool, String>(true, '\u{1f600}\u{1f600}n');
MapEntry<bool, String>? var164 = MapEntry<bool, String>(false, ' y5');
MapEntry<double, bool> var165 = MapEntry<double, bool>(0.66921355048448, true);
MapEntry<double, bool>? var166 = MapEntry<double, bool>(0.3118989686183653, true);
MapEntry<double, double> var167 = MapEntry<double, double>(0.06328602033156461, 0.8899560622593021);
MapEntry<double, double>? var168 = MapEntry<double, double>(0.24784620904915788, 0.9023735322993796);
MapEntry<double, int> var169 = MapEntry<double, int>(0.3548334194180355, 26);
MapEntry<double, int>? var170 = MapEntry<double, int>(0.9029084221537595, 12);
MapEntry<double, String> var171 = MapEntry<double, String>(0.5667299044904968, '');
MapEntry<double, String>? var172 = MapEntry<double, String>(0.18856530046799314, 'JhzNFPa');
MapEntry<int, bool> var173 = MapEntry<int, bool>(20, true);
MapEntry<int, bool>? var174 = MapEntry<int, bool>(34, true);
MapEntry<int, double> var175 = MapEntry<int, double>(15, 0.02684426288126729);
MapEntry<int, double>? var176 = MapEntry<int, double>(48, 0.9216141638566021);
MapEntry<int, int> var177 = MapEntry<int, int>(7, 22);
MapEntry<int, int>? var178 = MapEntry<int, int>(36, 3);
MapEntry<int, String> var179 = MapEntry<int, String>(14, '5@');
MapEntry<int, String>? var180 = MapEntry<int, String>(14, 'Y');
MapEntry<String, bool> var181 = MapEntry<String, bool>('M\u{1f600}', true);
MapEntry<String, bool>? var182 = MapEntry<String, bool>('QXH#F', false);
MapEntry<String, double> var183 = MapEntry<String, double>('R', 0.7923702325221137);
MapEntry<String, double>? var184 = MapEntry<String, double>('1zA\u{1f600}', 0.27996566129850486);
MapEntry<String, int> var185 = MapEntry<String, int>('f0', 14);
MapEntry<String, int>? var186 = MapEntry<String, int>('2Gpb', 37);
MapEntry<String, String> var187 = MapEntry<String, String>('0+L', 'X\u{1f600}Hx');
MapEntry<String, String>? var188 = MapEntry<String, String>('1Wo\u{1f600}(@', 'G');

@pragma("vm:always-consider-inlining")
@pragma('KYN)')
Map<int, bool> foo0(Error par1, TypeError? par2, int par3){
  if (par3 >= 4) {
    return <int,bool>{
      (-(var15[-9]!)) : true,
      (-(((Float32x4.yzww as int) ?? -40))) : false,
      par3 : ((false ?? (((RuneIterator.at('3zj\u{1f600}My8', 35)).moveNext()) ? ((((Int32x4.fromFloat32x4Bits(Float32x4(0.5650715750790751, 0.5147392042810944, 0.7603225994428727, 0.5337940072579301))).withX(9007199254740991))).flagW) : ((var35).flagZ))) ^ (((false ? RegExp('h0Q') : var81)).isCaseSensitive))
    };
  }  print(MapEntry<int, String>(47, 'vO Sx1'));
  var149.forEach((loc0, loc1){
    try {
      var60 ??= IntegerDivisionByZeroException();
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      try {
        var80 ??= ((var41 && var133[var135[(false ? 0.5604678205112457 : 0.5328392695869218)]!]!) ? var75 : -37);
        var156 = <String,String>{
          '2xVuBtF' : 'A',
          '(V3J' : '\u2665',
          '&' : '&hXE',
          '@@\u2665Qh(' : 'WKXW)T&',
          'kU' : 'Ag4R6JW',
          'j' : '-i#R'
        };
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        var84 = loc0;
      }
    }
    try {
      // Single-line comment.
      return;

    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
((<int,String>{
        42 : 'U)E1',
        -84 : 'U'
      }).clear());
      var145.forEach((loc2, loc3){
        if ((!(false))) {
          var37 = var31[20]!;
          var51 = new TypeError();
        } else {
          var87 = RuneIterator.at('r\u2665y', 22);
          /**
           ** Multi-line
           ** documentation comment.
           */
          var86 ??= var86;
        }
        var48 ??= var63;
      });
    } finally {
      switch ((~((--var75)))){
        case 4256442047: {
          var91 = Symbol('9');
          break;
        }
        case 4256442057: {
          /*
           * Multi-line
           * comment.
           */
          var2 = (Endian.host);
          break;
        }
        case 4256442067: {
          var66 = var65;
          break;
        }
      }
      var78 ??= null;
    }
  });  return <int,bool>{
    34 : ((var45 <= Duration()) & (!((!(var0[var75]!)))))
  };
}

extension fooE0 on Set<String> {
  Map<String, double>? foo0_Extension0(Float64List? par1){
    // Single-line comment.
    switch ((-((var75--)))){
      case 1828430979: {
        try {
          var13 = Uint16List.fromList(Uint8List(11));
          {
            Map<String, double>? loc0 = <String,double>{
              var83 : 0.6179777341939767,
              ((((var125[(false ? var141[(var13[var137[var43]!]! >> var7[-51]!)]! : ((!(true)) ? false : true))]! ? (-((var125[true]! ? Duration() : var45))) : var45) >= (var45 * var43)) ? (true ? var93[2147483649]! : (true ? true : true)) : (var133[var43]! ? var149[var99[(true ? var5[var75]! : var75)]!]! : var93[-99]!)) ? var83 : var83) : var135[((true ^ var41) ? var43 : (var41 ? var111[var75]! : ((var135[0.10713373407553328]!).ceilToDouble() as double)))]!,
              (var125[false]! ? (false ? var139[0.8408280802731577]! : var83) : var83) : (true ? 0.6204223028256257 : (-((-(0.886440517992277))))),
              var83 : 0.3002877032679764,
              'D\u26659Be+I' : (-((var41 ? var43 : 0.9385233396329067))),
              (((Deprecated('D0!')).toString()) + var83) : ((-(var25[((false ? false : (var149['vr']! | var41)) ? var113[var9[-54]!]! : -86)]!)) + (38 * var43))
            };
            {
              int loc1 = 23;
              while (--loc1 > 0){
                for (double loc2 in var23){
                  var145 = <int,int>{
                    (~(-1)) : var75,
                    (Int32x4.xxxw as int) : loc1,
                    (-(loc1)) : (var17[(var41 ? var17[-88]! : -4)]! >> 36)
                  };
                }
              }
            }
          }
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
((var97).fillRange((--var75), var75, var76));
        }
        break;
      }
      case 1828430989: {
        try {
          var9 = var9;
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          {
            Float32List? loc0 = Float32List.fromList(Float32List(49));
            var171 = MapEntry<double, String>(0.5668950137703853, 'O');
          }
        } finally {
          var159 = new MapEntry<bool, double>(false, 0.004093183196499539);
        }
        break;
      }
      case 1828430999: {
        {
          int loc0 = 24;
          while (--loc0 > 0){
            {
              Int32List? loc1 = Int32List(4);
              /*
               * Multi-line
               * comment.
               */
              var64 ??= var64;
            }
            switch (((++var75) >>> (('4b').length as int))){
              case 3239665165: {
((var19).fillRange((~(loc0)), (Int32x4.yyyw as int), var76));
                break;
              }
              case 3239665173: {
                var37 *= var31[((var76 ?? null) ?? (var75++))]!;
                break;
              }
              case 3239665181: {
                par1 = ((((var25).sublist((Int32x4.wzzz as int), (var76 ?? 12)))).sublist((Int32x4.wwzw as int), (Float32x4.wzww as int)));
                break;
              }
            }
          }
        }
        break;
      }
    }
    print(var111);    return var152;
  }

  @pragma("vm:prefer-inline")
  Map<bool, int> foo0_Extension1(StringBuffer? par1, MapEntry<int, String> par2, int par3){
    if (par3 >= 16) {
      return (true ? <bool,int>{
        ((!(false)) || var41) : (DateTime.thursday as int),
        var125[true]! : (var75--),
        var41 : -27
      } : (var93[19]! ? var129 : (false ? <bool,int>{
        (bool.hasEnvironment(var155[var83]!)) : (Float32x4.xyww as int)
      } : <bool,int>{
        (!(true)) : -2,
        false : (~(var19[10]!))
      })));
    }    var106 = <int>{29};    return (var133[(true ? (var93[var19[-70]!]! ? 0.08559774226740102 : 0.0746238332297825) : (-(0.319101904682757)))]! ? <bool,int>{
      (!(false)) : (32 ^ (((Uri.parseIPv6Address('3', (-(var17[-76]!)), -97))).indexOf((++var75), (false ? -74 : -80)) as int)),
      (false ^ (var149[var83]! ? var133[var43]! : var149[var147[var75]!]!)) : var75,
      ((!(true)) ? var93[(var75 ~/ 0.32770212864662884)]! : true) : (++var75),
      (((var109[-89]! ? true : true) ? var23 : var25) == <bool,bool>{
        (!(false)) : var141[(var41 ? 29 : (var75--))]!
      }) : (Float32x4.ywxx as int),
      true : (DateTime.december as int),
      ((new RegExp('')).isUnicode) : (Float32x4.xywy as int)
    } : (var41 ?     fooE0(var107).foo0_Extension1(StringBuffer(23), MapEntry<int, String>(47, ''), par3 + 1) : ((!(false)) ? <bool,int>{
      var41 : -29,
      ((27).isEven) : ((false | var41) ? (var75--) : -21),
      false : var9[(var125[(var41 ? true : var125[var41]!)]! ? var15[-67]! : var75)]!,
      false : (var133[var127[(!(false))]!]! ? var9[48]! : (~((-10 & var75))))
    } : <bool,int>{
      ((!(true)) ? (false & (!(var41))) : true) : var9[-59]!,
      var41 : 37,
      true : 40,
      (var141[-41]! ? (var133[var25[17]!]! ? (false ? (true & var41) : true) : var41) : (!(false))) : (var75--)
    })));
  }

  Uint8List foo0_Extension2(RangeError par1, Expando<String>? par2, MapEntry<int, String>? par3, int par4){
    if (par4 >= 44) {
      return Uint8List.fromList(Uint8List(18));
    }    var100 = <String>['', 'VdR', (String.fromCharCode(43)), (String.fromCharCode(var17[-33]!)), ((var41 ? var133[var43]! : (null ?? var41)) ? var83 : 'buiqBn')];
    /**
     ** Multi-line
     ** documentation comment.
     */
    for (int loc0 in (Uint64List.fromList(((Int16List.fromList(Uint8ClampedList(31)) + Int16List.fromList(Int16List(7))) + Uint8ClampedList.fromList(Int8List(24)))))){
      {
        Map<bool, int>? loc1 = var130;
        for (String loc2 in ((false ? var99 : var99) + var99)){
          var143 = <int,double>{
            (((StringBuffer(2)).isEmpty) ? 40 : -25) : var43,
            20 : (-((var41 ? 0.7528486857714196 : var43))),
            (loc0 | 23) : (var44 ?? (-(0.021810571167111048))),
            (Int32x4.zxyw as int) : (true ? ((Float32x4.splat(0.8020492297996425)).w as double) : (0.17460896024454553 ?? <int,double>{
              (-((var75 >> var9[-77]!))) : (true ? var43 : (double.parse((var84 ?? 'SAT\u{1f600}z')) as double)),
              (var75--) : (-(var43)),
              (Uint8ClampedList.bytesPerElement as int) : var43,
              ((((0.4609490910438564 ?? var43) % var79)).ceil() as int) : (-(0.18539482199244028)),
              (Int32x4.zyyx as int) : 0.5274936787543629
            }[(-21 >> var153[var83]!)]!)),
            var137[(-(0.3281569540811785))]! : var127[(!((!(true))))]!
          };
        }
        var145.forEach((loc2, loc3){
          if (false) {
            /**
             ** Multi-line
             ** documentation comment.
             */
            var63 = StateError('M\u2665e');
            for (Float32x4 loc4 in Float32x4List(33)){
              var134 = var134;
              var91 = new Symbol('T8LEP');
            }
          } else {
            var170 = MapEntry<double, int>(0.3341589897217355, 32);
          }
          var163 = MapEntry<bool, String>(true, 'XzXyx');
        });
      }
    }    return Uint8List(10);
  }


}

extension fooE1 on Map<double, int> {
  @pragma("vm:prefer-inline")
  Float32x4? foo1_Extension0(Set<double>? par1, Int32x4List? par2, int par3){
    if (par3 >= 34) {
      return ((var34 ?? var34) ?? Float32x4.splat(0.9813866592657382));
    }    return     (var137).foo1_Extension0(<double>{(0.9994924563990261 + 2147483648), 0.5146866934244714, var43, ((0.42291941830215296).roundToDouble() as double), (0.6836101810140598 / var75)}, (var41 ? (var41 ? Int32x4List(25) : Int32x4List(18)) : Int32x4List(13)), par3 + 1);
  }

  Map<int, String>? foo1_Extension1(Endian par1, Uint8List? par2, int par3){
    if (par3 >= 49) {
      return var148;
    }    throw (((false ? 0.9288595198289623 : ((false ? var23[-44]! : 0.053560105461818774) - var79))).ceilToDouble() as double);
  }

  @pragma("vm:always-consider-inlining")
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  Symbol foo1_Extension2(){
    try {
      for (int loc0 in (Uint64List.fromList(((!(true)) ? var97 : (('oUM').codeUnits))))){
        var60 = (((bool.hasEnvironment(var83)) ?? (!(var41))) ? UnimplementedError('2') : var73);
        for (int loc1 = 0;loc1 < 3;loc1++){
          var64 ??= StateError('\u{1f600}\u2665@e2');
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      {
        int loc0 = 36;
        while (--loc0 > 0){
          /// Single-line documentation comment.
          var129.forEach((loc1, loc2){
            {
              MapEntry<String, bool> loc3 = var181;
              var48 ??= UnsupportedError('\u2665@Pv75\u{1f600}');
            }
            var178 = ((false ? false : var133[0.2755952387934649]!) ? MapEntry<int, int>(35, 0) : MapEntry<int, int>(33, 6));
          });
        }
      }
    }    return (Symbol.empty);
  }


}

extension fooE2 on MapEntry<int, String> {
  Map<String, bool>? foo2_Extension0(int par1){
    if (par1 >= 2) {
      return <String,bool>{
        ((UnimplementedError('')).toString()) : var41,
        (((!(var41)) ? '' : 'QH') ?? ('mP' * 5)) : (var41 ? var41 : var125[var41]!)
      };
    }    print(RangeError(44));
    print((var41 ?     fooE2(var179).foo2_Extension0(par1 + 1) : var150));    return <String,bool>{
      (')WlIA# ' * 49) : (!(false)),
      (Uri.decodeFull(var83)) : var41,
      (((-(Duration())) < (-(Duration()))) ? var155[(((var59).toString()) + var83)]! : (((var155[(false ? var131[(var79 > -17)]! : var83)]!).isNotEmpty) ? var83 : 'oR')) : ((var41 ? (true ? false : (!(true))) : var149['']!) ? false : ((StringBuffer(6)).isNotEmpty)),
      'A5k' : (false ? (((-((Duration.minutesPerDay as int)))).isEven) : (-78 < 0.5427444811231288)),
      (var139[(log2e as double)]! + (var84 ?? (true ? '#li' : 'T\u{1f600}Q\u2665'))) : ((var141[var75]! & ((!(((new RegExp('I\u2665Q')).hasMatch('\u2665it&5PP')))) ^ var109[var75]!)) ? ((bool.fromEnvironment(var83)) ? false : var41) : (true ? true : (bool.hasEnvironment(((!(false)) ? var83 : var99[var7[var11[49]!]!]!))))),
      '6jtd\u26659' : var133[0.44196825405144546]!
    };
  }

  @pragma("vm:entry-point")
  MapEntry<String, String>? foo2_Extension1(int par1){
    if (par1 >= 48) {
      return MapEntry<String, String>('a\u{1f600}4ffs', 'h');
    }((var87).reset((var75--)));
    var130 = <bool,int>{
      false : 42,
      var41 : (-(6442450945))
    };    return MapEntry<String, String>('', '');
  }


}

extension fooE3 on MapEntry<bool, bool> {
  @pragma("vm:always-consider-inlining")
  MapEntry<double, bool>? foo3_Extension0(int par1){
    if (par1 >= 20) {
      return MapEntry<double, bool>(0.012755613080518424, true);
    }    /**
     ** Multi-line
     ** documentation comment.
     */
    throw var51;
  }


}

extension fooE4 on Set<String> {
  Expando<bool> foo4_Extension0(Map<int, String> par1, int par2){
    if (par2 >= 11) {
      return var0;
    }    {
      Map<double, int>? loc0 = <double,int>{
        0.5652012722387785 : (-(-15)),
        0.14207239682628525 : (false ? (~(((Uint8List(7)).length as int))) : (Int32x4.zxxy as int)),
        (var41 ? (0.3871868528558552 - 29) : 0.5410369069039519) : 43,
        var43 : (~((Float32x4.yzyw as int))),
        (var135[(false ? (-(var43)) : 0.1885151539012222)]! % var43) : (++var75)
      };
      if ((!(var41))) {
        var135 = var135;
      }
    }    return var109;
  }

  @pragma("vm:entry-point")
  MapEntry<int, int>? foo4_Extension1(Duration par1, int par2){
    if (par2 >= 22) {
      return var178;
    }    var127.forEach((loc0, loc1){
      {
        int loc2 = 16;
        while (--loc2 > 0){
          {
            int loc3 = 0;
            do {
              var53 = ArgumentError.value(48, 'u', 35);
            } while (++loc3 < 11);
          }

          /// Single-line documentation comment.
          var129.forEach((loc3, loc4){
            var63 = var63;
          });
        }
      }
    });    return (false ? MapEntry<int, int>(37, 26) : MapEntry<int, int>(0, 4));
  }

  Map<String, int>? foo4_Extension2(int par1){
    if (par1 >= 11) {
      return var154;
    }    var71 = var71;    return (var0[((((-51).truncateToDouble() as double)).compareTo(var43) as int)]! ? var154 : <String,int>{
      '' : (var153[var83]! ^ var75),
      ((((Runes('S')).iterator)).currentAsString) : (var75++)
    });
  }


}

mixin class X0 {
  num fld0_0 = 0.9832211981104042;
  Float64x2List? fld0_1 = new Float64x2List(38);

  @pragma("vm:entry-point")
  Uint16List? foo0_0(){
    /// Single-line documentation comment.
    for (int loc0 = 0;loc0 < 16;loc0++){
      throw WeakReference<double>(0.5657221195309101);
    }    return var14;
  }

@override
  @pragma("vm:always-consider-inlining")
  Expando<double>? call(IndexError par1, int par2, int par3){
    print(((bool.hasEnvironment('Q+Q5\u2665#x')) ? Duration() : Duration()));    return Expando<double>('');
  }

  void run() {
    /**
     ** Multi-line
     ** documentation comment.
     */
    if ((Duration() <= var45)) {
      var62 = UnimplementedError('uA-');
      {
        int loc0 = 0;
        do {
          /**
           ** Multi-line
           ** documentation comment.
           */
          try {
            /// Single-line documentation comment.
            var60 ??= IntegerDivisionByZeroException();
            var6 = var6;
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            var165 = new MapEntry<double, bool>(0.5507657984019697, false);
          }
          var172 ??= (var133[(false ? (-(0.9971471222645694)) : (var41 ? (true ? var111[var17[31]!]! : var25[loc0]!) : (false ? var43 : 0.7715100465336481)))]! ? MapEntry<double, String>(0.40509493953581965, 'y') : MapEntry<double, String>(0.15297802983272668, '9'));
        } while (++loc0 < 38);
      }

    }
    var99 = <String>['c2H\u{1f600}', 'MDZ\u2665L', 'Eb', 'S+vAn1', 'hL', '\u2665@jo\u2665\u{1f600}', 'QAqJ'];
  }
}

extension XE0 on X0 {
  List<bool>? foo0_Extension0(int par1){
    if (par1 >= 43) {
      return var94;
    }    return <bool>[(!(true)), var141[(~(2147483647))]!];
  }


}

class X1 extends X0 {
  IntegerDivisionByZeroException fld1_0 = new IntegerDivisionByZeroException();
  Map<bool, String> fld1_1 = <bool,String>{
    false : ' f'
  };
  Set<bool>? fld1_2 = <bool>{true, false};
  Map<int, bool>? fld1_3 = <int,bool>{
    4294967297 : false,
    15 : true,
    41 : false,
    -94 : false,
    13 : true,
    -34 : false
  };

  FormatException foo1_0(Expando<int> par1, Set<int>? par2, MapEntry<String, int>? par3){
    for (int loc0 = 0;loc0 < 26;loc0++){
      var103 = <double>{0.921334391917213};
      print((((var35).flagY) ? MapEntry<double, double>(0.3938718039182386, 0.785711940031897) : MapEntry<double, double>(0.9447413599421921, 0.6095856499643122)));
    }    return FormatException('GkgO8', 24, 31);
  }

@override
  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  Expando<double>? call(IndexError par1, int par2, int par3){
    /// Single-line documentation comment.
    {
      int loc0 = 10;
      while (--loc0 > 0){
        {
          int loc1 = 13;
          while (--loc1 > 0){
            switch ((((((<int>{(~(par3)), var9[20]!, par3}).difference(<int>{(Int32x4.xyyw as int), (~((var41 ? var7[var7[31]!]! : ((false ? par3 : (true ? var129[false]! : 17)) >>> -74))))}))).add(16)) ? (par3++) : ((-(var43)) ~/ 0.33341506088993167))){
              case 3485586045: {
                var88 = RuneIterator.at('U', 24);
                break;
              }
              case 3485586052: {
                var79 -= var43;
                break;
              }
              default: {
                var8 = var7;
                break;
              }
            }
            // Single-line comment.
            var114 = Expando<int>('@');
          }
        }
      }
    }    return Expando<double>('TUSEjp');
  }

  void run() {
    super.run();
    var140 = (var41 ? (true ? var140 : null) : ((var41 ? var125[var141[var5[-65]!]!]! : var141[20]!) ? <double,String>{
      0.8994429823886294 : '8!j',
      0.3964638359525353 : 'v',
      0.0381101040113464 : 'dYyj',
      0.6838554283259954 : '',
      0.8840707915193993 : '',
      0.8281947092340509 : 'm+\u{1f600}',
      0.7031503645643735 : 'J3z#zR'
    } : <double,String>{
      0.09901303612545709 : '\u{1f600}BvL',
      0.4534779596094264 : '',
      0.42743338280573717 : '3@'
    }));
  }
}

extension XE1 on X1 {
  Float64x2List? foo1_Extension0(Map<double, int> par1, Map<String, bool>? par2, Endian par3, int par4){
    if (par4 >= 46) {
      return null;
    }    if ((!((!(true))))) {
      try {
        {
          int loc0 = 0;
          do {
            var145 = <int,int>{
              ((--var75) | (Int32x4.zwzy as int)) : (Int32x4.wxyw as int),
              ((Float32x4.wxzx as int) ?? (-(42))) : (var75--),
              (Int32x4.yyyz as int) : (~((--var75))),
              38 : (((-(0.3071358404500061)) ~/ 0.46078043745049757) >> var9[(Float32x4.xzzz as int)]!),
              ((~((false ? 0 : (-((var141[(~(var11[loc0]!))]! ? (++var75) : (-(-22)))))))) >>> (~(16))) : loc0,
              (var75++) : (var93[(-(6442450944))]! ? (--var75) : (var109[(Duration.microsecondsPerHour as int)]! ? (false ? (Int32x4.zzxx as int) : 10) : ((((var105).add(3)) ? var0[(true ? var75 : var137[0.5024241444108722]!)]! : true) ? (var149[var83]! ? (var75++) : (Float32x4.zyxy as int)) : (Int32x4.xxxx as int)))),
              (Float32x4.zyyw as int) : (((~(var153[var131[true]!]!)) >> (--var75)) << 0)
            };
            var87 = RuneIterator(' !Ad@');
          } while (++loc0 < 7);
        }

      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        {
          Int32List? loc0 = Int32List.fromList(Int8List.fromList(Int16List.fromList(Uint16List.fromList(<int>[var13[3]!]))));
          switch (((!(true)) ? (-((-4294967296 & -98))) : (--var75))){
            case 2261007218: {
              switch ((((((var41 ? var89 : StringBuffer(17))).isNotEmpty) ? (!((var42 ?? true))) : ((true ? (Duration() * 0.6491355058514019) : var45) < (Duration() + Duration()))) ? (--var75) : (var75--))){
                case 1311198237: {
                  var80 = -88;
                  break;
                }
                case 1311198242: {
                  {
                    int loc1 = 0;
                    do {
                      /*
                       * Multi-line
                       * comment.
                       */
                      var14 = (Uint16List.fromList((false ? var5 : (var97 ?? Int16List.fromList(Int16List(6))))));
                      var70 = FormatException('e', 45, 3);
                    } while (++loc1 < 42);
                  }

                  break;
                }
                default: {
                  var177 = var177;
                  break;
                }
              }
              break;
            }
            case 2261007227: {
              if (false) {
                var153 = <String,int>{
                  (((RangeError.index(26, 41, '9', 'e', 22)).toString()) + fld1_1[var41]!) : ((!(var41)) ? (~((~(-53)))) : (var153[((false ? var41 : false) ? '' : var83)]! ^ var13[(-(var75))]!)),
                  (((Float32x4.xxxy as int)).toRadixString((--var75))) : var75,
                  'h@pVZ' : (-(((~(25)) & ((var93[(-(1))]! || (true ? var109[22]! : false)) ? var7[var75]! : -55))))
                };
                var172 ??= (var41 ? var172 : var172);
              } else {
                for (int loc1 in Uint32List(34)){
                  /*
                   * Multi-line
                   * comment.
                   */
                  var42 ??= ((-6).isOdd);
                }
                var153.forEach((loc1, loc2){
                  switch ((3 ?? var13[(-11 << (var43 ~/ 0.6451538886916942))]!)){
                    case 1178588083: {
                      try {
                        var116 ??= Expando<String>('');
                      } on OutOfMemoryError {
                        oom();
                      } on StackOverflowError {
                        oom();
                      } catch (exception, stackTrace) {
                        var183 = (true ? (((!(false)) && var41) ? new MapEntry<String, double>('b\u{1f600}QF', 0.39927279918986947) : var183) : MapEntry<String, double>('Gemz', 0.3497166731092475));
                      }
                      break;
                    }
                    case 1178588086: {
((var11).add(-9));
                      break;
                    }
                    case 1178588089: {
                      {
                        StringBuffer loc3 = (true ? StringBuffer(8) : var89);
                        var3 = (var41 ? ((var41 ?                         foo1_Extension1() : var0[-50]!) ? ByteData(47) : ByteData(8)) : (((var35).flagZ) ? ByteData(47) : var3));
                        var161 = MapEntry<bool, int>(false, 28);
                      }
                      break;
                    }
                  }
                  var7 = Uint8List(33);
                });
              }
              break;
            }
            default: {
              var187 = MapEntry<String, String>('', '+)R');
              break;
            }
          }
        }
      } finally {
((StringBuffer(38)).writeCharCode(9));
        {
          int loc0 = 37;
          while (--loc0 > 0){
            var36 ??= (var36 ?? Int32x4(3, 35, 34, 30));
          }
        }
      }
      print((((((-(var37))).scale((((((++var75) >> var11[4294967297]!)).truncateToDouble() as double) + 0.4564757728513664)))).withY(((Float32x4.zero()).y as double))));
    } else {
      throw var73;
    }
    throw StringBuffer(8);
  }

  @pragma("vm:entry-point")
  bool foo1_Extension1(){
    if (((((var75 > var43) | (!((!(var0[2147483649]!))))) && false) ? (((Int32x4.yxzw as int)).isEven) : true)) {
      return (Duration() < ((bool.parse('')) ? (-(Duration())) : (var41 ? (-(Duration())) : (Duration() * var79))));
    }    return ((RuneIterator.at('(hm', 33)).movePrevious());
  }

  @pragma("vm:entry-point")
@pragma('W')
  Endian? foo1_Extension2(Map<double, int>? par1, Int32List? par2, int par3){
    if (par3 >= 9) {
      return var2;
    }    print(new TypeError());
    try {
      print((var141[(Float32x4.xywz as int)]! ? ((false ? (var149[var83]! ? var133[0.6512225255171274]! : (((var147).isNotEmpty) ? ((var93[-83]! || (var75 <= 12)) | (Float64List.fromList(Float64List.fromList(<double>[0.8717049108167965])) == StackOverflowError())) : false)) :       foo1_Extension1()) ? (var149['ov\u2665M3gw']! ? FormatException('1zh', 41, 24) : FormatException('fz', 29, 31)) : FormatException('CU', 13, 34)) : var72));
      {
        int loc0 = 0;
        do {
          var19 = Int64List.fromList(<int>[(var141[var19[4]!]! ? loc0 : (~(var9[43]!))), var145[var129[var41]!]!]);
          for (int loc1 = 0;loc1 < 14;loc1++){
            var93 = var93;
          }
        } while (++loc0 < 10);
      }

    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      {
        RuneIterator loc0 = RuneIterator.at('hAq9', 1);
        if (var93[((!(false)) ? (var75++) : -99)]!) {
          var67 = ((var93[var75]! ? (((StringBuffer(32)).isEmpty) || ((var41 ? false : true) ? ((var81).isCaseSensitive) : var41)) : ((!(false)) ?           foo1_Extension1() : (!((var41 ^ (var149['eaLxS7C']! ? false : (var43 < var79))))))) ? StackOverflowError() : var67);
        }
      }
      for (int loc0 in var5){
        try {
          if ((          foo1_Extension1() & (!(var133[0.005428282217188607]!)))) {
            var105 = ((<int>{            if (((0.4642136087708928).isInfinite))-15
            else (((!(false)) ? var75 : -73) << (var75++)), (-(-4294967295)),             ...<int>{(Int32x4.zxyw as int), var17[var7[(var75--)]!]!, var75, var75}, (Int32x4.wxzz as int), (var75--), -7,             ...<int>{(((-57 >>> 4294967295) | 29) << (DateTime.february as int))}}).difference(<int>{            if (            foo1_Extension1())var75, (Float32x4.zywx as int), (var125[var149['k\u2665v']!]! ? (var125[false]! ? ((-93 ?? -67) ?? -71) : -79) : 17)}));
          }
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          /// Single-line documentation comment.
          var130 = <bool,int>{
                        foo1_Extension1() : var113[(-70 & (++var75))]!,
            (!(var41)) : -75
          };
          var22 = (          foo1_Extension1() ? null : Uint64List.fromList(new Uint64List(40)));
        }
        var111 = Expando<double>('-pGcvn-');
      }
    } finally {
      throw <double>{0.38973913473531396, 0.2959271895473261, ((0.4093857345233354).floorToDouble() as double), (0.7084612371351545 * var75), (var135[0.167126018573874]! * var79)};
    }    return (Endian.big);
  }


}

class X2 extends X0 {
  MapEntry<int, String>? fld2_0 = MapEntry<int, String>(38, 'E(8');
  Int16List? fld2_1 = Int16List(48);
  int fld2_2 = -99;

  @pragma("vm:never-inline")
  MapEntry<String, String>? foo2_0(FormatException? par1, ConcurrentModificationError? par2, MapEntry<int, String> par3, int par4){
    if (par4 >= 37) {
      return var188;
    }    if (((0.7613861898470313 > ((!(true)) ? 0.045632410485373365 : var75)) ? ((false ? var41 : true) ? true : (true & var133[0.8014891314698703]!)) : (var99 == MapEntry<double, int>(0.7364728645952154, 45)))) {
      {
        RegExp? loc0 = (var109[-4294967295]! ? (((((RegExp('\u{1f600}Rw5 HV')).isMultiLine) ? (var45 == UnsupportedError('\u2665')) : true) | (var133[((!(true)) ? var43 : 0.7860104165340159)]! ? (((var109[((-55 << 2147483647) << (var137[var143[-36]!]! << 26))]! ^ var141[var145[-19]!]!) ? (var43 * (-(var79))) : 19) >= -96) : var41)) ? RegExp('X8WF\u26652') : RegExp('7GHFi&#')) : var82);
        switch ((--fld2_2)){
          case 2262512710: {
            /*
             * Multi-line
             * comment.
             */
            print(MapEntry<String, bool>('', true));
            break;
          }
          case 2262512711: {
            var128 = <bool,double>{
              false : ((var125[(var41 || var41)]! ? ((var75).isEven) : (((((((((0.34197612844715).roundToDouble() as double)).isNegative) ? var87 : var87)).movePrevious()) ? (-(Duration())) : Duration()) >= var45)) ? ((!((var141[var75]! | (!(((StringBuffer(12)).isEmpty)))))) ? (-(((!(true)) ? var43 : 0.3178085976558096))) : var43) : var135[((0.9550109456503857).roundToDouble() as double)]!),
              false : (var0[(('\u{1f600}q\u2665!yim' == var139) ? 32 : var129[true]!)]! ? ((((StringBuffer(33)).isEmpty) ? (var109[(Float32x4.wwyy as int)]! ? 0.5944288035598152 : 0.7161133805255793) : 0.7352456317977809) * fld2_2) : 0.038795244010282004),
              ((<int,String>{
                (var41 ? (Int32x4.xxwy as int) : var113[(-(46))]!) : var147[(-(var75))]!,
                (Float32x4.wzww as int) : 'TrClsY9',
                (var75++) : var83
              }).isNotEmpty) : var43
            };
            break;
          }
          default: {
            var131 = var131;
            break;
          }
        }
      }
    } else {
      print(UnimplementedError(''));
      var174 = var173;
    }    return MapEntry<String, String>('vC', '1N@dA');
  }

@override
  @pragma("vm:always-consider-inlining")
  @pragma("vm:never-inline")
  Expando<double>? call(IndexError par1, int par2, int par3){
    if (par3 >= 48) {
      return (((var41 ? false : var41) ? ((var105).add(par3)) : (false ? (true ? true : (!(((RuneIterator.at('', 41)).movePrevious())))) : (true ? true : var93[11]!))) ? new Expando<double>('\u26650\u266529q') : Expando<double>(''));
    }    if (true) {
      try {
        /// Single-line documentation comment.
        {
          Set<int> loc0 = <int>{(--fld2_2)};
          var54 = var55;
        }
        var6 = var5;
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        {
          int loc0 = 49;
          while (--loc0 > 0){
            var61 = var61;
          }
        }
      } finally {
        var159 = var159;
        {
          int loc0 = 29;
          while (--loc0 > 0){
            throw par1;
          }
        }
      }
    }    return (((fld2_2 >= 0.5874221057618867) ? var41 : ((((var85).iterator)).movePrevious())) ? Expando<double>('') : var112);
  }

  void run() {
    super.run();
    {
      int loc0 = 34;
      while (--loc0 > 0){
        if (true) {
          /**
           ** Multi-line
           ** documentation comment.
           */
          var46 = Duration();
        }
      }
    }
  }
}

extension XE2 on X2 {
  Float32x4? foo2_Extension0(double? par1, int par2){
    if (par2 >= 37) {
      return Float32x4.fromFloat64x2(Float64x2.splat(0.46099589096965077));
    }    for (int loc0 in Uint8ClampedList(30)){
      throw (false ? ((((var43).isFinite) && (var45 <= var45)) ? ((false ? (var0[-99]! ? (var149[var139[0.8403767275035998]!]! || (var41 && var149[((IndexError.withLength(12, 49)).toString())]!)) : true) : var0[-73]!) ? 0.8399563339647392 : 0.4759283290700477) : (var43 / (var41 ? var79 : (((0.2846302283697756).isNaN) ? (var125[var41]! ? fld2_2 : var43) : -76)))) : var43);
    }
    var159 = MapEntry<bool, double>(true, 0.9563419687989203);    return (var34 ?? (    foo2_Extension0(0.9447697610904123, par2 + 1) ?? var34));
  }


}

class X3 extends X2 {
  Expando<int> fld3_0 = Expando<int>('dx');
  MapEntry<double, double> fld3_1 = MapEntry<double, double>(0.8486842748376695, 0.7695626802734965);

  Uint16List? foo3_0(int par1){
    if (par1 >= 13) {
      return ((Uint16List(48)).sublist((++var75), var76));
    }    if (((!(((!(var149['D\u26659']!)) ? false : (!(false))))) && var125[(false ? false : false)]!)) {
      var23 = new Float32List(28);
      {
        int loc0 = 43;
        while (--loc0 > 0){
          {
            int loc1 = 0;
            do {
              var171 = var171;
            } while (++loc1 < 47);
          }

        }
      }
    }
    {
      int loc0 = 0;
      do {
        var143.forEach((loc1, loc2){
          // Single-line comment.
          switch (var75){
            case 1388205776: {
              var149.forEach((loc3, loc4){
                var121 = WeakReference<int>(36);
                var106 = (Set<int>.identity());
              });
              break;
            }
            case 1388205777: {
              var100 = var100;
              break;
            }
            case 1388205778: {
              var153.forEach((loc3, loc4){
                var136 = <double,double>{
                  0.4734425985750679 : 0.02760941544842732,
                  0.9081164431316844 : 0.32578169668468715,
                  0.41056835325038454 : 0.09634323179944271,
                  0.8902207644635309 : 0.4285798353883691,
                  0.07512420809958231 : 0.9971037017052321
                };
                var47 = new StateError('');
              });
              break;
            }
          }
((Uint64List.fromList(Uint8ClampedList(10))).fillRange(var17[39]!, (6442450944 ?? (false ? (7 >>> loc0) : ((true ? var13[(Float32x4.yzyx as int)]! : -61) ^ var19[loc1]!))), var76));
        });
      } while (++loc0 < 13);
    }
    return var14;
  }

@override
  @pragma("vm:prefer-inline")
  Expando<double>? call(IndexError par1, int par2, int par3){
    if (par3 >= 8) {
      return       X2()((var93[(-28 >>> 20)]! ? par1 : par1), (Float32x4.yzzy as int), 0);
    }    var131.forEach((loc0, loc1){
      {
        int loc2 = 17;
        while (--loc2 > 0){
          if (((!((var41 ^ var125[((new RegExp('')).isCaseSensitive)]!))) & ((!((!(var41)))) ? var109[loc2]! : (true & false)))) {
            {
              int loc3 = 0;
              do {
                var137 = <double,int>{
                  0.05845516531491479 : -68,
                  0.7643709088668218 : 14,
                  0.7385217370815554 : 2,
                  0.5586063831915324 : 42
                };
              } while (++loc3 < 35);
            }

            var7 = Uint8List.fromList(Int16List.fromList(Int16List.fromList(Int64List(39))));
          } else {
            var172 ??= var171;
          }
        }
      }
    });
((((!((true ^ true))) ? new StringBuffer(36) : StringBuffer(27))).clear());    return Expando<double>('+a\u{1f600}ObtS');
  }

  void run() {
    super.run();
    try {
      switch ((RangeError.checkNotNegative((var75++), ((var125[(true ? false : true)]! || ((0.20870071773081245).isInfinite)) ? ('8\u{1f600}(\u{1f600}7XQ' ?? ((!(var93[(-(12))]!)) ? (var131[var41]! + '') : (var83 + ((true ? var131[var109[-97]!]! : 'K') + ' -H')))) : ((((var43).toStringAsExponential((var76 ?? (var76 ?? var76))))).toLowerCase())), (((var81).pattern) ?? ((var81).pattern))) as int)){
        case 3027120747: {
          /**
           ** Multi-line
           ** documentation comment.
           */
          var4 ??= new ByteData(26);
          break;
        }
        case 3027120751: {
(((true ? var11 : var21)).clear());
          break;
        }
        default: {
          var119 = var119;
          break;
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      {
        int loc0 = 48;
        while (--loc0 > 0){
          var61 = UnimplementedError('Gr1nmV#');
        }
      }
      var120 = var119;
    }
  }
}

extension XE3 on X3 {
  Int64List? foo3_Extension0(int par1){
    if (par1 >= 25) {
      return Int64List(8);
    }    {
      int loc0 = 0;
      do {
        break;

      } while (++loc0 < 2);
    }

    print(var152);    return Int64List.fromList(Int64List.fromList(Int32List(7)));
  }


}

main() {
  try {
    foo0(UnimplementedError('qnHX'), var52, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    fooE0(var107).foo0_Extension0(var26);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var107).foo0_Extension0() throws');
  }
  try {
    var107.foo0_Extension1(var90, (false ? MapEntry<int, String>(23, 'Y') : MapEntry<int, String>(43, 'F+')), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var107.foo0_Extension1() throws');
  }
  try {
    var107.foo0_Extension2(RangeError.value(0.21806701570031517, 'ivK\u2665l', '2@7QQ'), Expando<String>(''), (var0[(var75--)]! ? MapEntry<int, String>(16, '4UU\u2665A-') : var180), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var107.foo0_Extension2() throws');
  }
  try {
    var137.foo1_Extension0(<double>{0.18259709274595648, 0.8531803261340027, 0.6181949385442798, 0.006854758368517899, 0.6562781295144038}, Int32x4List(11), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var137.foo1_Extension0() throws');
  }
  try {
    var137.foo1_Extension1((((Duration() < Duration()) ? var41 : true) ? var1 : var1), Uint8List(38), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var137.foo1_Extension1() throws');
  }
  try {
    (var137).foo1_Extension2();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var137).foo1_Extension2() throws');
  }
  try {
    fooE2(var179).foo2_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE2(var179).foo2_Extension0() throws');
  }
  try {
    var179.foo2_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var179.foo2_Extension1() throws');
  }
  try {
    var157.foo3_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var157.foo3_Extension0() throws');
  }
  try {
    (var107).foo4_Extension0(<int,String>{
      41 : 'GPy',
      45 : 'aV',
      12 : 'k)\u2665MbIN',
      42 : '',
      -74 : ''
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var107).foo4_Extension0() throws');
  }
  try {
    (var107).foo4_Extension1((-((-(var45)))), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var107).foo4_Extension1() throws');
  }
  try {
    (var107).foo4_Extension2(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var107).foo4_Extension2() throws');
  }

  try {
    X0().foo0_0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0()((true ? var57 : IndexError.withLength(35, 7)), (Int32x4.xzwx as int), (var75--));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    (X0()).foo0_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X0()).foo0_Extension0 throws');
  }
  try {
    X1().foo1_0(var113, null, var186);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_0 throws');
  }
  try {
    X1()(var57, 33, ((false ? var149[(String.fromEnvironment((var83 + var83)))]! : var109[var75]!) ? var75 : (true ? ((var75++) | (true ? (var75--) : (-(-56)))) : var75)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    X1().foo1_Extension0(<double,int>{
      0.07991690040650767 : 1,
      0.650097494526203 : 1
    }, var150, (Endian.little), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension0 throws');
  }
  try {
    XE1(X1()).foo1_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE1(X1()).foo1_Extension1 throws');
  }
  try {
    X1().foo1_Extension2(<double,int>{
      0.6947960371514794 : 42
    }, Int32List(2), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension2 throws');
  }
  try {
    X2().foo2_0(var72, (var125[var41]! ? ConcurrentModificationError(27) : ConcurrentModificationError(35)), MapEntry<int, String>(46, 'D+#\u{1f600}'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_0 throws');
  }
  try {
    X2()(((var141[0]! ? true : var133[var127[true]!]!) ? IndexError(5, 34, ' !', '\u{1f600}M\u2665bGI', 32) : IndexError.withLength(45, 43)), var75, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2() throws');
  }
  try {
    (X2()).foo2_Extension0((var41 ? 0.09164947059627082 : var44), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X2()).foo2_Extension0 throws');
  }
  try {
    X3().foo3_0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3().foo3_0 throws');
  }
  try {
    X3()(var57, (var75--), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3() throws');
  }
  try {
    (X3()).foo3_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X3()).foo3_Extension0 throws');
  }
  try {
    X3().run();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3().run() throws');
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