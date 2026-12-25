// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 132 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Map<bool, int>? var0 = <bool,int>{
  false : 6,
  false : -87,
  false : 12,
  false : 20,
  true : -44
};
Endian var1 = (Endian.little);
Endian? var2 = (Endian.big);
ByteData var3 = ByteData(15);
ByteData? var4 = ByteData(36);
Int8List var5 = Int8List(48);
Int8List? var6 = Int8List.fromList(Int32List(49));
Uint8List var7 = Uint8List.fromList(Int32List(42));
Uint8List? var8 = new Uint8List(47);
Uint8ClampedList var9 = Uint8ClampedList.fromList(Uint8List(34));
Uint8ClampedList? var10 = Uint8ClampedList(47);
Int16List var11 = Int16List(30);
Int16List? var12 = new Int16List(38);
Uint16List var13 = Uint16List.fromList(Int64List(28));
Uint16List? var14 = Uint16List.fromList(Uint64List(32));
Int32List var15 = Int32List.fromList(Uint8ClampedList.fromList(<int>[-70, -19]));
Int32List? var16 = Int32List(8);
Uint32List var17 = Uint32List(27);
Uint32List? var18 = Uint32List(28);
Int64List var19 = Int64List.fromList(Uint32List.fromList(Uint8List(42)));
Int64List? var20 = Int64List.fromList(<int>[-71, 48, -25, if (true)9007199254740992, 1, -41]);
Uint64List var21 = Uint64List.fromList(Uint8List(22));
Uint64List? var22 = Uint64List.fromList(Int16List.fromList(Uint16List.fromList(Int8List(3))));
Float32List var23 = Float32List.fromList(Float32List(16));
Float32List? var24 = Float32List(45);
Float64List var25 = Float64List(9);
Float64List? var26 = Float64List(37);
Float32x4List var27 = Float32x4List(46);
Float32x4List? var28 = Float32x4List(0);
Int32x4List var29 = Int32x4List(18);
Int32x4List? var30 = Int32x4List(48);
Float64x2List var31 = Float64x2List(43);
Float64x2List? var32 = new Float64x2List(44);
Float32x4 var33 = Float32x4.splat(0.9212132071318856);
Float32x4? var34 = Float32x4(0.5317757308861512, 0.21933464700877325, 0.7145345904723399, 0.24969420958821686);
Int32x4 var35 = Int32x4.bool(true, false, false, false);
Int32x4? var36 = Int32x4.fromFloat32x4Bits(Float32x4.fromFloat64x2(Float64x2(0.8815165433728569, 0.04221790317710605)));
Float64x2 var37 = Float64x2.fromFloat32x4(Float32x4.fromFloat64x2(Float64x2.splat(0.4019040159807)));
Float64x2? var38 = new Float64x2(0.1626037050013195, 0.09351334886759499);
Deprecated var39 = Deprecated('uG4');
Deprecated? var40 = Deprecated('XdoznjF');
bool var41 = false;
bool? var42 = false;
double var43 = 0.8384619809145513;
double? var44 = 0.9410500489079802;
Duration var45 = Duration();
Duration? var46 = Duration();
Error var47 = Error();
Error? var48 = Error();
AssertionError var49 = AssertionError(24);
AssertionError? var50 = AssertionError(3);
TypeError var51 = TypeError();
TypeError? var52 = TypeError();
ArgumentError var53 = ArgumentError.value(14, '6C', 14);
ArgumentError? var54 = ArgumentError.notNull('W\u{1f600}');
RangeError var55 = RangeError.value(26, 'OiNBH', 'iQ');
RangeError? var56 = RangeError.index(33, 44, 'Nmh8', 'Dz', 26);
IndexError var57 = IndexError(14, 48, '3\u2665PY\u{1f600}', 'wWeI3Z', 44);
IndexError? var58 = new IndexError(40, 4, '2', 'q+Y', 31);
UnsupportedError var59 = UnsupportedError('VJ');
UnsupportedError? var60 = UnsupportedError('St1q');
UnimplementedError var61 = UnimplementedError('\u{1f600}y)n\u{1f600}');
UnimplementedError? var62 = UnimplementedError('b');
StateError var63 = StateError('TT\u{1f600}df-\u2665');
StateError? var64 = StateError('');
ConcurrentModificationError var65 = ConcurrentModificationError(31);
ConcurrentModificationError? var66 = ConcurrentModificationError(8);
StackOverflowError var67 = StackOverflowError();
StackOverflowError? var68 = StackOverflowError();
Exception var69 = Exception(32);
Exception? var70 = Exception(11);
FormatException var71 = FormatException('JcIVn', 22, 4);
FormatException? var72 = FormatException('&lpf6DS', 12, 47);
IntegerDivisionByZeroException var73 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var74 = IntegerDivisionByZeroException();
int var75 = 31;
int? var76 = -87;
Null var77 = null;
Null? var78 = null;
num var79 = 0.02344874465419655;
num? var80 = -82;
RegExp var81 = new RegExp('');
RegExp? var82 = RegExp('riTdA9');
String var83 = 'GveHjg';
String? var84 = null;
Runes var85 = Runes('');
Runes? var86 = Runes('8R');
RuneIterator var87 = RuneIterator.at('F\u2665o#a)v', 8);
RuneIterator? var88 = RuneIterator('');
StringBuffer var89 = StringBuffer(36);
StringBuffer? var90 = StringBuffer(6);
Symbol var91 = Symbol('AG\u{1f600}Vd&');
Symbol? var92 = Symbol('\u{1f600}1U4\u{1f600}');
List<bool> var93 = <bool>[true, false];
List<bool>? var94 = <bool>[false, false, false, true, true];
List<double> var95 = <double>[0.7115216848087482, 0.7337830099357859, 0.7080556039585026, 0.6682966922463495, 0.9712662691518389, 0.6991325342262839];
List<double>? var96 = Float32List.fromList(Float32List(6));
List<int> var97 = Uint16List(19);
List<int>? var98 = Int64List.fromList(<int>[39]);
List<String> var99 = <String>['s', '+Z'];
List<String>? var100 = <String>['qCkfR', '', '\u2665n\u2665X', 'TBYV\u2665e', '12\u{1f600}p'];
Set<bool> var101 = <bool>{true};
Set<bool>? var102 = <bool>{true};
Set<double> var103 = <double>{0.7282532373621402, 0.010468782476397043};
Set<double>? var104 = <double>{0.4955785527325557, 0.9777106446833874, 0.8135790380450472};
Set<int> var105 = <int>{if (false)5
else -16, ...<int>{-99, 37, -23, 32, 35}};
Set<int>? var106 = <int>{-75, -19};
Set<String> var107 = <String>{'55M7v-m', '', 'oV 8', 'G0P!t', 't#X'};
Set<String>? var108 = <String>{'EJQ', 'e wOB', 'q\u{1f600}Lh', 'FLP5', 'QWAqBPj', 'lijQ\u{1f600}('};
Expando<bool> var109 = Expando<bool>('jJk');
Expando<bool>? var110 = Expando<bool>('XjYIPq');
Expando<double> var111 = Expando<double>(' xtK)');
Expando<double>? var112 = Expando<double>('PMd\u2665Hvp');
Expando<int> var113 = Expando<int>('MjhAG');
Expando<int>? var114 = Expando<int>('Tn W');
Expando<String> var115 = Expando<String>('G');
Expando<String>? var116 = Expando<String>('7Xiu#R');
WeakReference<bool> var117 = WeakReference<bool>(true);
WeakReference<bool>? var118 = WeakReference<bool>(true);
WeakReference<double> var119 = WeakReference<double>(0.38099414536583587);
WeakReference<double>? var120 = WeakReference<double>(0.38511665235781123);
WeakReference<int> var121 = WeakReference<int>(13);
WeakReference<int>? var122 = WeakReference<int>(8);
WeakReference<String> var123 = WeakReference<String>('S\u2665rrjz');
WeakReference<String>? var124 = WeakReference<String>('W');
Map<bool, bool> var125 = <bool,bool>{
  true : false
};
Map<bool, bool>? var126 = <bool,bool>{
  false : false,
  false : true,
  false : false,
  false : false
};
Map<bool, double> var127 = <bool,double>{
  true : 0.7696637952095583,
  true : 0.47038979346583576,
  false : 0.75903938229497,
  false : 0.5390836976187153
};
Map<bool, double>? var128 = <bool,double>{
  true : 0.6717915203948993
};
Map<bool, int> var129 = <bool,int>{
  false : 2147483649,
  false : 42,
  true : -51
};
Map<bool, int>? var130 = <bool,int>{
  false : -47,
  true : -5,
  true : -89,
  false : -24
};
Map<bool, String> var131 = <bool,String>{
  true : '-',
  false : 'eic9A',
  true : 'ta',
  true : 'B4X',
  true : '(',
  false : '(i\u{1f600}('
};
Map<bool, String>? var132 = <bool,String>{
  true : 'WqFRsL',
  true : 'TB\u{1f600}X\u{1f600})h',
  true : 'mZK',
  true : 'x'
};
Map<double, bool> var133 = <double,bool>{
  0.9057992814297008 : true,
  0.9222802966775141 : true,
  0.0547330017793245 : false,
  0.9663070560569721 : false
};
Map<double, bool>? var134 = <double,bool>{
  0.25944021203165335 : false,
  0.25936382722102314 : true,
  0.23687322247408016 : true,
  0.6055023927772675 : false
};
Map<double, double> var135 = <double,double>{
  0.43212570618634205 : 0.7223579992714578,
  0.404640456653824 : 0.1829458981533696,
  0.0063118626451279525 : 0.9316859230146227
};
Map<double, double>? var136 = null;
Map<double, int> var137 = <double,int>{
  0.44879276797519374 : 11,
  0.5594898355390018 : 8,
  0.24168459900962314 : -26,
  0.24781669636381387 : -61,
  0.891477001137242 : 0,
  0.03375356415906794 : -57
};
Map<double, int>? var138 = <double,int>{
  0.8627702014176666 : 2147483649,
  0.02439877467781426 : -84
};
Map<double, String> var139 = <double,String>{
  0.18643893969561076 : 'UKM&(tH',
  0.560211578698497 : '\u2665S\u2665pKs',
  0.6271997327058971 : 'iQZVqY!',
  0.9294389189308971 : 'iMn',
  0.7778679324835335 : '8l e'
};
Map<double, String>? var140 = <double,String>{
  0.21928466917277922 : '!G\u{1f600}XB',
  0.4608007232098974 : 'b'
};
Map<int, bool> var141 = <int,bool>{
  -67 : false,
  -38 : true
};
Map<int, bool>? var142 = <int,bool>{
  8589934591 : true,
  4294967296 : false,
  -70 : true,
  -17 : false
};
Map<int, double> var143 = <int,double>{
  -38 : 0.9280466463611481,
  6 : 0.15560176372328638,
  2147483649 : 0.8103618432788874,
  -4294967296 : 0.22959817366464075,
  -9 : 0.5385656303537405
};
Map<int, double>? var144 = <int,double>{
  34 : 0.04778005268993091,
  -58 : 0.14506215685567736,
  15 : 0.9562584660780922,
  15 : 0.9756901237594612,
  9 : 0.12702861628590656,
  -64 : 0.9030138488168203
};
Map<int, int> var145 = <int,int>{
  -90 : 28,
  -44 : -49,
  3 : -30,
  -74 : 42,
  6442450943 : -88,
  -91 : -79
};
Map<int, int>? var146 = <int,int>{
  -98 : 39,
  -4294967296 : 16,
  0 : -8,
  -25 : -4294967296
};
Map<int, String> var147 = <int,String>{
  -70 : '8 6vVd',
  -66 : 'p@uN-7\u2665',
  34 : '9iPqBO'
};
Map<int, String>? var148 = <int,String>{
  -50 : '',
  -1 : 'BMd\u2665cg',
  -95 : 'owr#1'
};
Map<String, bool> var149 = <String,bool>{
  '\u2665Qp7\u{1f600}I' : false,
  '\u{1f600}V' : true,
  '!n8 7Y' : false
};
Map<String, bool>? var150 = <String,bool>{
  '5T\u2665Kp' : true
};
Map<String, double> var151 = <String,double>{
  'l6di' : 0.14749103794092855,
  'AWOluam' : 0.8255571783927651,
  'v!4A' : 0.7673518827883493
};
Map<String, double>? var152 = <String,double>{
  'v\u2665O8g' : 0.7795716273217677,
  '7td' : 0.09950803074735703,
  '@U' : 0.6947978901250925,
  'MzaU6' : 0.6444773405482754,
  ' 7+L\u{1f600}EY' : 0.3627166469300326,
  '' : 0.9215975940107163
};
Map<String, int> var153 = <String,int>{
  'GlU' : -6,
  'y' : 49,
  '5gpx3' : 3,
  'cH(V' : -50,
  '2U0\u2665OT-' : 10,
  '' : 42
};
Map<String, int>? var154 = <String,int>{
  'Z' : 9,
  'eVKx' : -1,
  '' : -2,
  '6\u{1f600}Yh5' : -71,
  'C2t9xT!' : 6442450944,
  '0Joa&4' : 33
};
Map<String, String> var155 = <String,String>{
  'quL2\u{1f600}1' : 'G',
  'wZV' : 'b1o',
  'ApH\u26655\u2665l' : 'iP',
  'BqG@Vd1' : 'Zbag'
};
Map<String, String>? var156 = <String,String>{
  'xiaaf' : 'Y)FG)Pc',
  '8MU' : 'f#\u2665',
  'LO\u{1f600}dhz' : 'lEE\u2665W8T',
  '3xQm' : 'Pmb+\u{1f600}',
  'N-cq' : '\u{1f600}\u{1f600}RB'
};
MapEntry<bool, bool> var157 = MapEntry<bool, bool>(true, true);
MapEntry<bool, bool>? var158 = MapEntry<bool, bool>(false, true);
MapEntry<bool, double> var159 = MapEntry<bool, double>(false, 0.5730786578121778);
MapEntry<bool, double>? var160 = MapEntry<bool, double>(false, 0.06304715647489467);
MapEntry<bool, int> var161 = MapEntry<bool, int>(true, 13);
MapEntry<bool, int>? var162 = MapEntry<bool, int>(false, 26);
MapEntry<bool, String> var163 = MapEntry<bool, String>(true, 'ycaH');
MapEntry<bool, String>? var164 = MapEntry<bool, String>(true, '');
MapEntry<double, bool> var165 = MapEntry<double, bool>(0.5678862507059066, true);
MapEntry<double, bool>? var166 = new MapEntry<double, bool>(0.7168458867012214, false);
MapEntry<double, double> var167 = MapEntry<double, double>(0.6265648337123011, 0.030540133219625454);
MapEntry<double, double>? var168 = MapEntry<double, double>(0.4852671923991604, 0.5056690345573572);
MapEntry<double, int> var169 = MapEntry<double, int>(0.5028421408085093, 15);
MapEntry<double, int>? var170 = MapEntry<double, int>(0.6929170955357435, 42);
MapEntry<double, String> var171 = new MapEntry<double, String>(0.33174097273672365, 'T\u{1f600}n+e6+');
MapEntry<double, String>? var172 = MapEntry<double, String>(0.8417657211709878, 'Y');
MapEntry<int, bool> var173 = MapEntry<int, bool>(38, true);
MapEntry<int, bool>? var174 = MapEntry<int, bool>(33, true);
MapEntry<int, double> var175 = MapEntry<int, double>(49, 0.45317983545527096);
MapEntry<int, double>? var176 = MapEntry<int, double>(45, 0.5774656780399662);
MapEntry<int, int> var177 = MapEntry<int, int>(35, 39);
MapEntry<int, int>? var178 = MapEntry<int, int>(29, 5);
MapEntry<int, String> var179 = MapEntry<int, String>(7, 'EjxCm');
MapEntry<int, String>? var180 = MapEntry<int, String>(0, '');
MapEntry<String, bool> var181 = MapEntry<String, bool>('\u{1f600}Ia9', false);
MapEntry<String, bool>? var182 = new MapEntry<String, bool>('\u2665\u{1f600}', false);
MapEntry<String, double> var183 = MapEntry<String, double>('', 0.8790889093445218);
MapEntry<String, double>? var184 = MapEntry<String, double>('PUh6##', 0.313855415679719);
MapEntry<String, int> var185 = MapEntry<String, int>('', 40);
MapEntry<String, int>? var186 = MapEntry<String, int>('mkkM84', 5);
MapEntry<String, String> var187 = MapEntry<String, String>('\u{1f600}dY dh(', 'dRC\u{1f600}o');
MapEntry<String, String>? var188 = MapEntry<String, String>('LInV', 'B\u{1f600}c');

@pragma("vm:prefer-inline")
Set<bool>? foo0(Expando<String> par1){
  return var102;
}

extension fooE0 on MapEntry<double, int> {
  MapEntry<bool, bool>? foo0_Extension0(int par1){
    if (par1 >= 21) {
      return (var41 ? MapEntry<bool, bool>(false, true) : MapEntry<bool, bool>(true, true));
    }    var102 = <bool>{true, (((((var83 + 'p\u{1f600}u') == Runes('')) ? var155['\u26658z1']! : (('Q').padLeft(33, 'g')))).endsWith('')), (var41 ? false : ((!(true)) ? (var125[true]! ? var109[var11[var19[(DateTime.august as int)]!]!]! : true) : var41)), (((true ? StringBuffer(21) : StringBuffer(6))).isEmpty), var141[((var93[(Int32x4.ywyz as int)]! ? var149['Z']! : var93[-23]!) ? (Int32x4.zzww as int) : -26)]!};    return var158;
  }


}

extension fooE1 on RuneIterator {
  Int8List? foo1_Extension0(MapEntry<double, bool>? par1, UnsupportedError? par2, int par3){
    if (par3 >= 46) {
      return Int8List.fromList(Uint8List(14));
    }    var135.forEach((loc0, loc1){
      switch (((var76 ?? var75) | (var79 ~/ 0.7500091575982055))){
        case 2069394958: {
          try {
            /*
             * Multi-line
             * comment.
             */
            var31 = var31;
            if (((var35).flagZ)) {
              var132 = <bool,String>{
                false : 'l )',
                false : 'DTbaZQ'
              };
            } else {
              // Single-line comment.
              var167 = MapEntry<double, double>(0.3780848836753652, 0.6611228794125984);
              var158 ??= new MapEntry<bool, bool>(true, true);
            }
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            var98 = Uint8ClampedList.fromList(Uint32List.fromList(new Int32List(41)));
            /*
             * Multi-line
             * comment.
             */
            var64 = var63;
          }
          break;
        }
        case 2069394962: {
          var26 = ((var25).sublist((49 | (Int32x4.xwwy as int)), (Float32x4.zxxy as int)));
          break;
        }
        case 2069394966: {
          var153.forEach((loc2, loc3){
            var50 = AssertionError(39);
          });
          break;
        }
      }
      /// Single-line documentation comment.
      if (var93[(true ? (++var75) : (var75 & ((true ? var41 : true) ? (false ? -93 : 20) : 38)))]!) {
        /*
         * Multi-line
         * comment.
         */
        {
          int loc2 = 21;
          while (--loc2 > 0){
            var97 = (new Int64List(23) + (Uint64List.fromList(Uint8List(19)) + var13));
            throw var181;
          }
        }
      } else {
        // Single-line comment.
        {
          int loc2 = 0;
          do {
            var31 = Float64x2List(20);
            var94 = (var41 ? <bool>[true, false, true] : <bool>[false, false]);
          } while (++loc2 < 11);
        }

        switch ((~((var75--)))){
          case 3352542934: {
            var41 = true;
            break;
          }
          case 3352542944: {
            var157 = MapEntry<bool, bool>(false, true);
            break;
          }
          case 3352542954: {
            if (true) {
              {
                Map<String, String> loc2 = <String,String>{
                  'JTP' : 'E',
                  'o' : '1K!Z',
                  'cK0' : '+MAre',
                  'wkd!#' : '-c\u{1f600}',
                  '' : 'aA',
                  'LS' : 'W\u26656sgRN'
                };
                var180 = MapEntry<int, String>(46, '\u{1f600}OpOMK');
                var113 = Expando<int>('#D\u2665r');
              }
            }
            break;
          }
        }
      }
    });    return (((((bool.hasEnvironment(var139[(acos(var151['DOWc']!) as double)]!)) ? <int,String>{
      (++var75) : var83
    } : var147)).isEmpty) ? var6 : var6);
  }


}

extension fooE2 on List<double> {
  List<bool> foo2_Extension0(MapEntry<String, String>? par1, int par2){
    if (par2 >= 26) {
      return var93;
    }    {
      int loc0 = 0;
      do {
        var137 = var137;
      } while (++loc0 < 35);
    }

    switch (((Int32x4.fromFloat32x4Bits(Float32x4.zero())).y as int)){
      case 2407867365: {
        switch (-29){
          case 2035085579: {
            var146 = (false ? <int,int>{
              (Float32x4.zxwz as int) : ((!(((-(0.39586389298359326)) > 4294967297))) ? -47 : (~(var137[var23[var75]!]!))),
              var11[-62]! : (var109[(var75++)]! ? (~(var75)) : var75),
              ((2147483647 << var11[44]!) << 23) : var7[2147483647]!
            } : <int,int>{
              var19[var75]! : (Float32x4.wyyy as int),
              var75 : (var43 ~/ 0.28466051321843444),
              var129[var93[(--var75)]!]! : ((++var75) >>> ((var133[0.6982794376987143]! ? var41 : var93[var75]!) ? var75 : (var41 ? -16 : (Uint32List.bytesPerElement as int))))
            });
            break;
          }
          case 2035085589: {
            /*
             * Multi-line
             * comment.
             */
            var135.forEach((loc0, loc1){
              var144 = var143;
              var22 = var22;
            });
            break;
          }
          default: {
            switch ((Float32x4.yzzy as int)){
              case 2239163162: {
                var94 = var94;
                break;
              }
              case 2239163164: {
                /// Single-line documentation comment.
                {
                  WeakReference<String> loc0 = var123;
                  // Single-line comment.
                  var166 = null;
                }
                break;
              }
              default: {
                var71 = var71;
                break;
              }
            }
            break;
          }
        }
        break;
      }
      case 2407867369: {
        {
          int loc0 = 27;
          while (--loc0 > 0){
            var87 = RuneIterator.at('E8#b', 11);
            {
              int loc1 = 0;
              do {
                var60 = UnimplementedError('pfD');
              } while (++loc1 < 31);
            }

          }
        }
        break;
      }
      default: {
        var133.forEach((loc0, loc1){
          /// Single-line documentation comment.
          var94 = ((!(((bool.fromEnvironment('hqU42J')) ?? ((!((!(false)))) || true)))) ? <bool>[true] : <bool>[true, true, true, false]);
        });
        break;
      }
    }    return <bool>[(var42 ?? (false ? (var133[0.828660912335803]! ? (((var81).hasMatch('xQp')) ? (var42 ?? false) : var41) : true) : (var41 ? (var133[var135[var43]!]! ? true : var149[var83]!) : false))), var125[false]!, ((var75 ?? var79) > 18), false];
  }

  Float32List foo2_Extension1(int par1){
    if (par1 >= 41) {
      return var23;
    }    for (int loc0 = 0;loc0 < 26;loc0++){
((StringBuffer(1)).clear());
      var145.forEach((loc1, loc2){
        throw var137;
      });
    }    return Float32List(10);
  }

@pragma('srmUMX\u{1f600}')
  UnimplementedError? foo2_Extension2(Set<int> par1, RegExp? par2, RuneIterator? par3, int par4){
    if (par4 >= 45) {
      return UnimplementedError('L24\u{1f600} ');
    }    for (int loc0 = 0;loc0 < 6;loc0++){
      {
        Map<double, int>? loc1 = null;
        try {
          var7 = (Uint8List.fromList((true ? var19 : ((Uri.parseIPv4Address(('h11mim' ?? 'lJ\u26655yh'))) ?? Uint8ClampedList.fromList(Uint16List.fromList(Int8List.fromList(Int32List(20))))))));
          var183 = MapEntry<String, double>('p', 0.15831458364200157);
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          // Single-line comment.
          var58 ??= IndexError.withLength(30, 46);
          var68 = new StackOverflowError();
        }
      }
      continue;

    }    return UnimplementedError('c8 -95');
  }


}

extension fooE3 on StackOverflowError {
  Null? foo3_Extension0(MapEntry<int, int>? par1, ByteData par2, Map<String, bool> par3){
    {
      int loc0 = 1;
      while (--loc0 > 0){
        if (true) {
          var140 = (var141[(-(var75))]! ? <double,String>{
            0.26772017910297763 : var147[29]!
          } : <double,String>{
            0.16452903880201952 : '\u2665I(sCi'
          });
          for (int loc1 in var17){
(((var9 ?? var13)).add(44));
            var4 ??= par2;
          }
        }
      }
    }    return ((!(((true ? false : (var41 && (true ? true : (var45 >= (var45 - Duration()))))) && false))) ? null : null);
  }

  Int32x4List? foo3_Extension1(MapEntry<String, bool> par1, WeakReference<double> par2, List<int>? par3){
    for (int loc0 in Int16List(16)){
((var15).fillRange((var41 ? 10 : loc0), (-80 >>> loc0), (Int32x4.yxwz as int)));
      for (Float64x2 loc1 in Float64x2List(3)){
        var59 = IntegerDivisionByZeroException();
        /*
         * Multi-line
         * comment.
         */
        var14 = Uint16List.fromList(Int16List(17));
      }
    }
    var150 = var149;    return ((var29).sublist((var75--), (var76 ?? (var75++))));
  }

  Map<double, double>? foo3_Extension2(MapEntry<double, String>? par1, Map<int, int>? par2){
    for (int loc0 in (false ? var9 : ((!(true)) ? var9 : Uint8ClampedList.fromList(Int32List.fromList(Uint32List.fromList(Uint8ClampedList.fromList(Int64List(23)))))))){
      try {
        {
          Map<String, double> loc1 = var151;
          var10 = (true ? var10 : Uint8ClampedList.fromList(<int>[(Int32x4.yzxw as int), var75, (var141[6442450944]! ? (~(-81)) : ((Float32x4.wwzz as int) << (~(15)))), 37]));
          var82 = var82;
        }
        var154 = var154;
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        switch (loc0){
          case 309746930: {
            for (double loc1 in (((((var43).isNegative) ? var25 : var25)).sublist(9, 19))){
              var162 = MapEntry<bool, int>(true, 40);
              if (false) {
                var179 = var179;
              } else {
                var23 = (false ?                 var23.foo2_Extension1(0) : var23);
                throw IntegerDivisionByZeroException();
              }
            }
            break;
          }
          case 309746931: {
            switch (loc0){
              case 3393294574: {
                {
                  Map<bool, double> loc1 = <bool,double>{
                    var149['n']! : (-(var135[var43]!)),
                    var41 : var23[(-(var15[(var75--)]!))]!,
                    ((false ? (var41 && true) : var93[(loc0 << var13[var21[(Float32x4.wzzx as int)]!]!)]!) ? true : ((!(var133[var43]!)) ? false : ((StringBuffer(14)).isNotEmpty))) : var151[(var83 * 25)]!,
                    var149[var83]! : (-((true ? var43 : 0.7610968783652731))),
                    ((((!((!((!(false)))))) ? (true ? (var7[var15[-76]!]! >> (Int32x4.yyww as int)) : loc0) : var153['faBm']!)).isOdd) : (-(0.33344978287366556))
                  };
                  var27 = var27;
                  var33 -= var27[(((var41 ? (Duration() < (-(var45))) : (('4').endsWith(var83))) ? 0.5461674429029115 : 0.11099222570620959) ~/ -38)]!;
                }
                break;
              }
              case 3393294580: {
                var169 = new MapEntry<double, int>(0.3594966702378706, 4);
                break;
              }
              case 3393294586: {
                if ((var141[(48 ~/ 0.8004904498109213)]! ^ (var109[39]! && (Duration() > (var41 ? var45 : (Duration() ?? Duration())))))) {
                  var161 = var161;
                  var122 ??= null;
                } else {
                  var109 = var109;
                }
                break;
              }
            }
            break;
          }
          case 309746932: {
            var72 ??= FormatException('&Py\u{1f600}h', 34, 16);
            break;
          }
        }
        var9 = var9;
      } finally {
        var109 = var109;
        var18 = Uint32List(32);
      }
      return <double,double>{
        var43 : (-((var93[(var41 ? (~(var129[var93[var75]!]!)) : 19)]! ? 0.9525276176134393 : var25[loc0]!))),
        (e as double) : (((false ? false : var125[((var109[(-93 ?? loc0)]! ? var133[0.33973976571051767]! : var41) ^ var109[(var75++)]!)]!) ? 4294967295 : 0.21735253231126173) / (var41 ? (var43 % (-(18))) : var43)),
        0.555800081916769 : 0.5695423067459068,
        var135[((false ? var41 : (!((var45 > var45)))) ? 0.08039583489696644 : (-((((-((sqrt1_2 as double)))).clamp(var95[var113[var75]!]!, var43) as double))))]! : (-(((var125[var41]! | true) ? 0.9156827318236014 : var95[(var75 << -70)]!)))
      };
    }    return var136;
  }


}

extension fooE4 on FormatException {
  @pragma("vm:never-inline")
  Int32x4List foo4_Extension0(){
    print(var69);    return var29;
  }

  @pragma("vm:prefer-inline")
  MapEntry<String, int> foo4_Extension1(Uint32List par1, double par2, Expando<String>? par3){
    return MapEntry<String, int>('2', 2);
  }


}

mixin class X0 {
  Symbol? fld0_0 = Symbol('3');
  ConcurrentModificationError? fld0_1 = ConcurrentModificationError(21);

@pragma('wW-')
  StringBuffer foo0_0(MapEntry<double, int>? par1, RuneIterator? par2){
((<int,String>{
      if ((((var79 * var43) < 45) ? (!((false ^ false))) : (0.47550965637514253 >= var79)))      var75 : var139[(((RuneIterator.at('\u{1f600}KmpT', 25)).moveNext()) ? 0.12515682831624098 : 0.45526300896677563)]!,
      ((((~((++var75))) >>> 9007199254740992)).floor() as int) : 'Lyk SFv'
    }).addAll(var147));
((Uint8List(6)).fillRange(var137[(-((((var89).isEmpty) ? var25[((('IB8O50').isEmpty) ? 0 : var19[(-87 >>> 1)]!)]! : ((0.3872921089411938 ?? 0.6637661708970165) ?? var43))))]!, (~(var145[(('o7\u2665Mj&X').length as int)]!)), (Int32x4.xxww as int)));    return var89;
  }

@override
  Int8List? call(Uint8ClampedList? par1, int par2, int par3, int par4){
    if (par4 >= 21) {
      return Int8List(11);
    }    if (var41) {
((var147).clear());
    }    return     X0()(Uint8ClampedList(6), ((var153[var83]! & -59) >>> (36 >>> (true ? 48 : 3))), (((-(var21[((true || ((-16).isEven)) ? par2 : par3)]!))).toSigned(17) as int), par4 + 1);
  }

  void run() {
((StringBuffer(11)).writeCharCode((~(-40))));
  }
}

extension XE0 on X0 {
@pragma('UUGDx')
  Map<int, int>? foo0_Extension0(Symbol par1, MapEntry<int, bool> par2){
    throw ((false ? var41 : false) ? Int32x4.fromFloat32x4Bits(Float32x4.zero()) : ((var35 ^ var29[(false ? (Float32x4.xywy as int) : (-(-4294967296)))]!) & (((Int32x4(46, 33, 4, 8)).shuffleMix(var35, (-(-77)))) ^ var35)));
  }

  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  MapEntry<int, String> foo0_Extension1(Set<bool> par1, StateError par2){
    var151.forEach((loc0, loc1){
      {
        Exception loc2 = FormatException('cC9\u2665V S', 6, 34);
        try {
          var102 = <bool>{true};
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          try {
            var81 = var81;
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            var187 = MapEntry<String, String>('8lW', 'g6BOcM');
          } finally {
            throw Float64List.fromList(Float32List.fromList(<double>[0.19924870396146888, 0.798536767401016, 0.5258392340500068]));
          }
        }
      }
      switch ((var75++)){
        case 3413869476: {
          var163 = var163;
          break;
        }
        case 3413869485: {
          throw <String,bool>{
            'A' : false,
            'sj@Au' : true,
            'Dn' : true,
            '' : false,
            '\u2665' : false
          };
          break;
        }
        default: {
          {
            ByteData loc2 = var3;
            var61 = UnimplementedError('(ffnVME');
          }
          break;
        }
      }
    });    return MapEntry<int, String>(16, 'AnZ');
  }


}

class X1 with X0 {
  bool fld1_0 = true;

  @pragma("vm:always-consider-inlining")
  @pragma("vm:never-inline")
  Map<int, int>? foo0_Extension0(Symbol par1, MapEntry<int, bool> par2){
    var94 = <bool>[((((<int,String>{
      (var137[0.3139400445875271]! & var17[var75]!) : '&Zm0r4D'
    }).isEmpty) ? false : false) || (bool.fromEnvironment(var83)))];
    {
      int loc0 = 34;
      while (--loc0 > 0){
        if ((bool.parse((var99[(--var75)]! * 48)))) {
          var27[var75] += Float32x4.fromFloat64x2(Float64x2.splat(0.6145936109175747));
          var2 = var1;
        }
        try {
((((!(var133[var43]!)) ? var5 : var13)).clear());
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var13 = (var125[var41]! ? Uint16List(35) : (var41 ? Uint16List.fromList(Uint32List.fromList(Uint64List(39))) : var13));
        }
      }
    }    return ((((var149[var83]! ? RuneIterator.at('2VCU8yO', 17) : ((((var83).runes)).iterator))).movePrevious()) ? <int,int>{
      (true ? (Float32x4.wwxy as int) : (Duration.millisecondsPerMinute as int)) : (19 | 8),
      ((var141[var153[') \u2665']!]! ? -33 : var17[var19[4294967296]!]!) ^ var75) : (++var75)
    } : <int,int>{
      (false ? (~(var15[(true ? (var9[16]! ^ var75) : var75)]!)) : (-(31))) : ((((var42 ?? false) ? (false ? true : var133[0.08261465724883699]!) : ((!(true)) || (!(var41)))) ? (var45 >= Duration()) : (false && var41)) ? (Int32x4.wyxw as int) : (-(-63))),
      (true ? -43 : var75) : (var76 ?? ((!(false)) ? 1 : var75)),
      (((var25[-66]!).toInt() as int) >> var75) : ((!(false)) ? (-((--var75))) : (~((++var75)))),
      (-80 ~/ 0.08523795161720615) : var21[var75]!,
      47 : (Float32x4.xyzy as int)
    });
  }

  @pragma("vm:entry-point")
  WeakReference<bool> foo1_0(FormatException par1, StringBuffer par2, Map<String, double>? par3){
    {
      Runes loc0 = (false ? Runes('MMo') : var85);
((((Uint8List.fromList(Uint16List(42))).sublist((Float32x4.zwyz as int), ((true ? var141[var75]! : (((var135[0.0844448130572204]!).isInfinite) ? true : false)) ? (var76 ?? -51) : (var76 ?? (49 ?? ((var21).length as int))))))).clear());
    }    return (false ? WeakReference<bool>(false) : WeakReference<bool>(true));
  }

@override
  @pragma("vm:always-consider-inlining")
  Int8List? call(Uint8ClampedList? par1, int par2, int par3, int par4){
    if (par4 >= 30) {
      return       (var87).foo1_Extension0(MapEntry<double, bool>(0.9013677242121357, false), new UnsupportedError('\u2665bvF@PN'), 0);
    }    if (fld1_0) {
      if (fld1_0) {
        for (int loc0 = 0;loc0 < 45;loc0++){
          var98 = var21;
          var137 = var137;
        }
        var166 = var165;
      } else {
        var132 = <bool,String>{
          (false ? (-73 <= 0.6363242373863165) : (!(false))) : var147[(--par3)]!,
          (!(((var125[true]! & var125[false]!) ? true : ((RegExp('HsN')).hasMatch('4'))))) : var83,
          var133[((fld1_0 ? 0.23941773796218135 : 0.9584838857519965) ?? 0.41930655207888967)]! : 'zQ J',
          false : '',
          false : ((((var15[-19]! << (var133[0.7548886276084164]! ? (false ? var9[var137[0.9724920090063375]!]! : (16 & var75)) : 49))).isOdd) ? ('Qumo' * 33) : var83),
          (((true ? RegExp('') : RegExp('\u2665'))).isMultiLine) : ''
        };
        var19 = var19;
      }
    } else {
      {
        int loc0 = 0;
        do {
          var34 = Float32x4.splat(0.6345536358534152);
          print(<int,double>{
            3 : ((0.5225049510162588).ceilToDouble() as double),
            (true ? (false ? var15[(--var75)]! : 23) : (--var75)) : ((var45 >= var45) ? var43 : (-((false ? (var149[var115[par3]!]! ? 0.5098858997372715 : 0.20029313455739184) : (((Float64x2.splat(0.2115578539556685) + var37)).y as double)))))
          });
        } while (++loc0 < 28);
      }

    }
    var151 = <String,double>{
      'mxH(\u{1f600}(' : ((((!(fld1_0)) ? (-(var43)) : var23[(var9[var75]! & (true ? 46 : var129[var149[var83]!]!))]!) + 0.8211271113016084) + 36),
      var83 : (((var41 ? var13[var11[(++var75)]!]! : (((RegExp('EhHz')).hasMatch('kx')) ? var75 : ((var45 <= (true ? Duration() : var45)) ? 27 : -30)))).truncateToDouble() as double),
      'c\u2665Wk2+' : var25[((var75 <= (true ? var43 : (-(0.2857916050897983)))) ? var13[(var141[(unicodeBomCharacterRune as int)]! ? (17 >> (++par3)) : -59)]! : (var109[(-(2))]! ? 2 : (var13[par2]! << 22)))]!
    };    return var6;
  }

  void run() {
    super.run();
((var87).reset((var75++)));
  }
}

extension XE1 on X1 {
@pragma('TQ84')
  MapEntry<int, double> foo1_Extension0(Int16List par1, Map<double, String> par2, int par3){
    if (par3 >= 10) {
      return var175;
    }    if ((var125[(var45 < (-(var45)))]! ? var125[true]! : (!(((((var81).isCaseSensitive) ?? var149['']!) ? false : (!(true))))))) {
      return MapEntry<int, double>(39, 0.6526889227131457);
    } else {
      return var175;
    }
  }

@pragma('o#E')
  Map<String, double> foo1_Extension1(){
    switch ((--var75)){
      case 520373922: {
        return ((!((((!(false)) ? var41 : var125[(!(true))]!) ^ ((false ? fld1_0 : var93[(--var75)]!) & var125[(!(var41))]!)))) ? <String,double>{
          var147[(var75 & (true ? (--var75) : -53))]! : (var41 ? var127[false]! : 0.187289430364602),
          (var84 ?? var83) : var43,
          (fld1_0 ? var139[((false ^ true) ? var43 : var43)]! : 'x6&') : (false ? 0.3325166672452716 : var151[var83]!),
          var83 : 0.6904087196235661
        } : <String,double>{
          ((!(false)) ? var83 : var99[(Duration.microsecondsPerHour as int)]!) : (-(0.21888159640970173)),
          var83 : (var93[(var75--)]! ? ((Float64x2.fromFloat32x4(Float32x4(0.24214590770165567, 0.7256954938388862, 0.4602751098081399, 0.5339150455412897))).x as double) : var43),
          ' 4P' : (atan(0.9974558882892227) as double)
        });
        break;
      }
      case 520373923: {
        var156 = <String,String>{
          'x' : var83,
          'lJ' : ((0.728170651876409).toString()),
          ((!(false)) ? '5c\u2665A!\u2665' : var83) : (((0.710935994629031).isInfinite) ? var115[(Duration.minutesPerDay as int)]! : (((var39).message) * 12)),
          ((((var35).flagZ) ? ((var81).pattern) : '') * 44) : ((UnsupportedError('+ZxKvG ')).toString())
        };
        break;
      }
      case 520373924: {
        if ((!(((var29[((-(var75)) & (true ? (fld1_0 ? var11[(-(var153[((Deprecated('oA-\u{1f600}FF')).message)]!))]! : -85) : (var129[false]! & -13)))]!).flagZ)))) {
          return <String,double>{
            'kPh' : var43,
            '\u{1f600}8JrKJ' : (double.parse('ESjWi') as double),
            var115[(Int32x4.wzzw as int)]! : (false ? ((-((0.902652788320408 - var75))) + var75) : (-(((!(true)) ? var43 : var127[((RegExp('Z\u2665HcIZr')).isMultiLine)]!)))),
            (('fW' + 'x') + 'psH+\u2665C') : var143[(++var75)]!,
            ('' + ((RegExp('!79')).pattern)) : (false ? (-(0.4143259805849906)) : (-(var135[var43]!))),
            var115[(-75 ?? (((!(var125[true]!)) ? fld1_0 : fld1_0) ? var153['te']! : (true ? ((var15).indexOf(var75, var75) as int) : (var75++))))]! : var111[(-75 | (false ? (-(var75)) : -4))]!
          };
        } else {
          {
            int loc0 = 37;
            while (--loc0 > 0){
              if ((!(var125[(Duration() > Duration())]!))) {
                var179 = new MapEntry<int, String>(41, '\u{1f600}7\u2665');
              }
            }
          }
          throw Float64x2(0.665580899605411, 0.9133785396552739);
        }
        break;
      }
    }    return var151;
  }

  WeakReference<int> foo1_Extension2(ArgumentError? par1, Map<int, String> par2, Uint8List par3){
    var155.forEach((loc0, loc1){
      {
        int loc2 = 18;
        while (--loc2 > 0){
          var121 = WeakReference<int>(37);
        }
      }
      {
        Expando<bool> loc2 = ((var45 <= (-((true ? var45 : ((true | var149['']!) ? (Duration() ~/ (var75++)) : var45))))) ? Expando<bool>('zFb(y\u2665') : var109);
        if (false) {
          switch ((((true ? (!(fld1_0)) : ((((var35).shuffle(var75))).flagY)) ? (false ? ((!(false)) ? (true ? (false ? var145[var21[var75]!]! : var17[var75]!) : -13) : var11[(var149['']! ? (Float32x4.xzyx as int) : var75)]!) : var75) : (var133[(-(var43))]! ? ((++var75) | var75) : (~(var75)))) ^ var5[(Int32x4.xwxy as int)]!)){
            case 966182354: {
              throw IntegerDivisionByZeroException();
              break;
            }
            case 966182361: {
              for (String loc3 in (var100 ?? var99)){
                try {
                  // Single-line comment.
                  var8 = (((!(true)) | fld1_0) ? Uint8List(46) : (((true ? Uint8List(9) : var7)).sublist((44 >>> -1), var76)));
                  var142 = var141;
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  var40 = Deprecated('0V-h\u{1f600}\u{1f600}');
                  var59 = UnimplementedError('\u{1f600}luxO');
                } finally {
                  var113 = Expando<int>('X!&');
                }
              }
              break;
            }
            default: {
              if (var125[((var141[12]! ? (true ? (<String>['2k(J@V'] == MapEntry<String, int>('xp', 15)) : (var125[fld1_0]! ? false : false)) : (!(var41))) ? (('T\u2665ELy1W').endsWith('nebK')) : (false ? (true ? var41 : ((fld1_0 && (bool.fromEnvironment('oK'))) ? (('5z1fvC').endsWith(('\u{1f600}Ypxl-g' + 'Qjkn'))) : false)) : true))]!) {
                var118 = WeakReference<bool>(false);
                /// Single-line documentation comment.
                var149 = <String,bool>{
                  '5zqrCO\u{1f600}' : false,
                  '+i' : true,
                  '0)l' : false,
                  '' : false
                };
              }
              break;
            }
          }
          print((var41 ? ((var43 > var79) ? var154 : (var41 ? null : (false ? (false ? (var41 ? var154 : var154) : <String,int>{
            '\u{1f600}Yj+cBN' : 9007199254740991
          }) : var154))) : <String,int>{
            '7' : 49,
            'eg+' : 1
          }));
        }
        var174 ??= MapEntry<int, bool>(4, true);
      }
    });    return ((!((!((!(var93[16]!)))))) ? (((('dL').endsWith('4\u2665')) ? (!(var109[-9]!)) : true) ? var121 : WeakReference<int>(44)) : WeakReference<int>(20));
  }


}

class X2 extends X1 {
  num fld2_0 = 0.2072058038432295;

  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  Exception? foo2_0(int par1){
    if (par1 >= 0) {
      return null;
    }    try {
      if ((!((('').isNotEmpty)))) {
        var28 = ((var109[-35]! | var93[(Float32x4.zxyz as int)]!) ? ((var27).sublist((33 ^ var75), var76)) : (var125[(!(false))]! ? Float32x4List(10) : (var133[0.40447518379127834]! ? var27 : Float32x4List(35))));
        var4 = ByteData(42);
      } else {
        var153.forEach((loc0, loc1){
          var141 = (((<int>{32, -2, 23, 12, 37}).add((((var147).isNotEmpty) ? -5 : ((38 ?? 0.2360670722517063) ~/ (-(0.3190796765314382)))))) ? var141 : <int,bool>{
            21 : false
          });
          var84 = '';
        });
      }
      try {
        /**
         ** Multi-line
         ** documentation comment.
         */
        var97 = <int>[(Float32x4.yxxx as int)];
        var181 = MapEntry<String, bool>('pk@', true);
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        var35 &= var35;
      } finally {
        if ((var125[(false ? (!((Duration() <= Duration()))) : var133[var135[(false ? var135[0.18317268179834656]! : (pi as double))]!]!)]! ? false : (bool.fromEnvironment((('+rJ').trimLeft()))))) {
          var145 = var145;
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      {
        MapEntry<String, double>? loc0 = MapEntry<String, double>('rAp\u{1f600}', 0.6485703505927111);
        print((((!((var41 | var41))) ? var141[48]! : (((Duration() ~/ (Float32x4.yxzw as int)) <= (var41 ? Duration() : new Duration())) ? ((bool.parse(var99[var7[-71]!]!)) ? var149[(base64Encode(<int>[var15[-24]!]))]! : (var125[false]! ? false : true)) : true)) ? <bool,String>{
          true : 'l',
          false : 'SYrpN',
          var41 : (Uri.encodeQueryComponent((((RegExp('Vtx')).pattern) + '2mRwO')))
        } : (var93[(-33 ?? 22)]! ? var132 : <bool,String>{
          true : 'Mf',
          true : var83,
          (!(var41)) : var83,
          (!(true)) : var147[var129[true]!]!
        })));
        var17 = Uint32List(20);
      }
    } finally {
      var18 = var17;
    }    return var73;
  }

@override
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  Int8List? call(Uint8ClampedList? par1, int par2, int par3, int par4){
    throw <int,String>{
      if (false)      (++par3) : ((var59).toString())
      else       (-((-((Float32x4.yyyy as int))))) : (var83 * 21),
      ((new Duration() <= var45) ? (par4--) : (~(5))) : (((new Deprecated('\u{1f600}4TE#')).message) * 8),
      (-((false ? (-((var41 ? (~(var153[')']!)) : par2))) : (par2--)))) : var83
    };
  }

  void run() {
    super.run();
    {
      int loc0 = 0;
      do {
        return;

      } while (++loc0 < 33);
    }

  }
}

extension XE2 on X2 {
  RangeError? foo2_Extension0(Set<double> par1, Map<String, int> par2){
((var147).clear());
    /// Single-line documentation comment.
    for (int loc0 = 0;loc0 < 49;loc0++){
      /*
       * Multi-line
       * comment.
       */
      return IndexError(26, 32, 'JD', 'jg\u{1f600}t', 12);
    }    return var55;
  }


}

class X3 with X0 {
  Int32List fld3_0 = Int32List(20);

  @pragma("vm:always-consider-inlining")
  List<double> foo3_0(Uint32List? par1, Map<int, bool>? par2, MapEntry<double, double>? par3){
    print(<int,int>{
      (Int32x4.yyzw as int) : (var5[(var41 ? var75 : -39)]! << (Int32x4.yyyz as int)),
      -4294967296 : ((-(var75)) ^ (Duration.millisecondsPerDay as int)),
      ((!(var41)) ? (~(var11[(--var75)]!)) : ((Float32x4.xyxx as int) | var11[var21[var75]!]!)) : (-((~(((var41 ? (var42 ?? (false ? var41 : true)) : false) ? (Float32x4.xwzz as int) : ((Int32x4(8, 6, 15, 46)).y as int)))))),
      (~(((((-(46)) * 0.4474309484716431) ~/ 6442450944) ^ (~(9007199254740991))))) : ((Float32x4.zyyx as int) << -11),
      var7[(Int32x4.zxxy as int)]! : ((0.006960473022180835).truncate() as int),
      (~(var75)) : fld3_0[(-(var19[var9[48]!]!))]!,
      var13[(--var75)]! : var75
    });    return ((!(false)) ? ((((' 845').isNotEmpty) ? var41 : ((var89).isNotEmpty)) ? Float64List.fromList(Float64List.fromList(<double>[var43])) : ((false ? false : var133[0.718042589183426]!) ? var95 : Float64List(7))) : (((var149[(null ?? 'rfOpl')]! & false) ? var41 : (!(true))) ? var95 : ((var125[(var41 ? false : ((var83).isNotEmpty))]! ? var41 : (var41 ? true : var41)) ? Float64List(14) : var95)));
  }

@override
  Int8List? call(Uint8ClampedList? par1, int par2, int par3, int par4){
    if (par4 >= 19) {
      return var6;
    }    throw <double,bool>{
      var43 : ((var41 ? ((Int32x4(38, 30, 48, 11)).flagZ) : false) && ((var89).isEmpty)),
      ((true ? ((var93[var129[false]!]! ? ((var43 + 0.4457142412059656) >= 8) : (!((!(true))))) ? (!(true)) : var41) : (var125[var93[-95]!]! ? (false ? true : ((var29[par3]!).flagZ)) : true)) ? (0.9811583594712414 + 0.06769228323979104) : var135[0.8958563173364271]!) : (false || var41),
      (sqrt2 as double) : var149[var83]!,
      0.6612118697870605 : var133[(0.1949797746722166 - var43)]!,
      ((0.641085645276135 - 0.9983834331878002) + 9007199254740992) : ((var83).isEmpty),
      0.5741653798594473 : (((!(var41)) ? var45 : Duration()) >= (var46 ?? Duration())),
      (var41 ? (-(0.18114262608477705)) : ((var93[var129[(!(((<int>{var75}).add(var13[par2]!))))]!]! ? (-(0.6463451267080333)) : ((-61).truncateToDouble() as double)) + ((!(var109[var75]!)) ? var43 : 2147483647))) : (!((!(var41))))
    };
  }

  void run() {
    super.run();
    return;

  }
}

extension XE3 on X3 {
  Map<bool, bool> foo3_Extension0(Uint8List par1, Map<int, int> par2, int par3){
    if (par3 >= 26) {
      return var125;
    }    print(((Float64x2List(31)).sublist((var149[var83]! ? ((false ? (true ? ((((new Runes('\u2665L')).iterator)).movePrevious()) : var41) : var141[var75]!) ? ((RuneIterator.at('PD5', 39)).rawIndex as int) : 27) : var75), -89)));    return (false ? ((var41 ? (((bool.hasEnvironment(var99[(var41 ? 30 : (Int32x4.zyxz as int))]!)) ? (var133[0.4579997610592781]! ? var43 : var79) : (var41 ? 0.18270884272441235 : 0.2949980999506049)) <= (var125[(!(var109[-95]!))]! ? var75 : 0.7373209292243246)) : (var109[(var41 ? -2147483649 : (var41 ? -36 : (Int32x4.wxwy as int)))]! & true)) ? ((!(var41)) ? var125 : var125) : var125) : ((bool.hasEnvironment('a-Sm)(')) ? <bool,bool>{
      (!((var149[var83]! ? true : true))) : var41,
      var41 : var41,
      (((var95[(~(var11[var75]!))]!).isFinite) ? (!(false)) : var41) : true
    } : var125));
  }

  @pragma("vm:never-inline")
  MapEntry<double, bool> foo3_Extension1(Set<String> par1, Null par2){
    try {
      print(ArgumentError.value(0, 'Qf', 30));
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      // Single-line comment.
      {
        int loc0 = 10;
        while (--loc0 > 0){
          /**
           ** Multi-line
           ** documentation comment.
           */
          for (int loc1 in var9){
            if ((((var131[true]!).isNotEmpty) ? var41 : false)) {
              var124 = WeakReference<String>('aLrBCCJ');
            }
          }
        }
      }
    }
    switch (21){
      case 913778016: {
        {
          StringBuffer? loc0 = StringBuffer(35);
          var32 = var32;
        }
        break;
      }
      case 913778024: {
        {
          int loc0 = 0;
          do {
            throw var131;
          } while (++loc0 < 38);
        }

        break;
      }
      default: {
        var80 ??= (-(31));
        break;
      }
    }    return var165;
  }


}

main() {
  try {
    foo0(var115);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    fooE0(var169).foo0_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var169).foo0_Extension0() throws');
  }
  try {
    var87.foo1_Extension0(MapEntry<double, bool>(0.1750998453285194, false), new IntegerDivisionByZeroException(), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var87.foo1_Extension0() throws');
  }
  try {
    var23.foo2_Extension0(MapEntry<String, String>('o@PK#\u2665T', 'S7'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var23.foo2_Extension0() throws');
  }
  try {
    var95.foo2_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var95.foo2_Extension1() throws');
  }
  try {
    var25.foo2_Extension2(var105, RegExp('oY'), RuneIterator.at('n0rN+uQ', 2), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var25.foo2_Extension2() throws');
  }
  try {
    fooE3(var67).foo3_Extension0(MapEntry<int, int>(36, 25), ByteData(38), var149);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE3(var67).foo3_Extension0() throws');
  }
  try {
    fooE3(var67).foo3_Extension1(MapEntry<String, bool>('Q', true), var119, (((Uint8ClampedList.fromList(Uint8List(43))).sublist((~(-22)), 33)) ?? Int32List.fromList(new Uint8ClampedList(49))));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE3(var67).foo3_Extension1() throws');
  }
  try {
    var67.foo3_Extension2(MapEntry<double, String>(0.06754122144283448, '\u{1f600}Xg'), var146);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var67.foo3_Extension2() throws');
  }
  try {
    var71.foo4_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var71.foo4_Extension0() throws');
  }
  try {
    var71.foo4_Extension1(Uint32List(42), (0.746781789824784 % (-(-55))), Expando<String>('mwzdi'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var71.foo4_Extension1() throws');
  }

  try {
    X0().foo0_0(MapEntry<double, int>(0.39013429037736014, 36), var88);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0()(Uint8ClampedList.fromList(Int32List.fromList(Uint16List.fromList(Uint32List.fromList(Int16List(26))))), (-((Int32x4.wwyx as int))), (-((var5[var129[var41]!]! ^ 7))), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    (X0()).foo0_Extension0(var91, var173);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X0()).foo0_Extension0 throws');
  }
  try {
    X0().foo0_Extension1(<bool>{true, true}, StateError('Z'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension1 throws');
  }
  try {
    X1().foo1_0(var71, new StringBuffer(49), <String,double>{
      '\u2665yuQXd' : 0.42606583467029013,
      'XJey\u2665' : 0.8381373335676985,
      '' : 0.6990434066368424,
      'dE' : 0.9800831110118663
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_0 throws');
  }
  try {
    X1()(new Uint8ClampedList(39), (~((-(38)))), (Float32x4.xwww as int), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    XE1(X1()).foo1_Extension0(((((Int32x4.fromFloat32x4Bits(Float32x4.splat(0.08476559393608063))).flagX) & (false ? var93[(var41 ? (~(-62)) : (true ? (Int32x4.zwww as int) : var21[1]!))]! : var93[var75]!)) ? var11 : Int16List.fromList(Uint64List(27))), <double,String>{
      0.3483142702767189 : ''
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE1(X1()).foo1_Extension0 throws');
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
    XE1(X1()).foo1_Extension2(var55, <int,String>{
      -6 : 'G+E',
      21 : '6gq',
      -61 : 'L4ZKB',
      -12 : 'l6xpr0e',
      -79 : ' cs'
    }, var7);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE1(X1()).foo1_Extension2 throws');
  }
  try {
    X0().foo0_0(MapEntry<double, int>(0.29326922836673086, 15), null);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X2().foo2_0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_0 throws');
  }
  try {
    X2()(Uint8ClampedList.fromList(<int>[-45, -2147483647, 30]), (49 ^ var129[var41]!), (Int32x4.yxzz as int), (--var75));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2() throws');
  }
  try {
    (X2()).foo2_Extension0(var103, <String,int>{
      'c\u{1f600}lOq' : 28,
      'Nxz' : 29
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X2()).foo2_Extension0 throws');
  }
  try {
    X3().foo3_0((Uint32List.fromList(var9)), <int,bool>{
      -1 : false,
      -35 : true
    }, MapEntry<double, double>(0.18448867187094165, 0.9456908734987951));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3().foo3_0 throws');
  }
  try {
    X3()(((((var75 >= var79) & var41) ? var93[(Float32x4.ywzy as int)]! : true) ? Uint8ClampedList.fromList(Uint8ClampedList(25)) : var10), (var109[((false | false) ? -4294967295 : 29)]! ? (-(var75)) : 9007199254740991), (var75 << (Float32x4.yxwy as int)), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3() throws');
  }
  try {
    (X3()).foo3_Extension0((((!(var41)) ? (!(var93[var75]!)) : (var75 > 1)) ? Uint8List(0) : var7), <int,int>{
      -86 : 25,
      29 : 2147483648,
      6 : -40
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X3()).foo3_Extension0 throws');
  }
  try {
    X3().foo3_Extension1(<String>{'QD1F-', '5j', 'Dn@', ''}, null);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3().foo3_Extension1 throws');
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