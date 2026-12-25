// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 147 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Map<double, String> var0 = <double,String>{
  0.806586107633732 : '\u{1f600}-',
  0.7027659163049711 : '7QHiaav',
  0.5803397019508518 : 'qXE'
};
Endian var1 = (Endian.big);
Endian? var2 = (Endian.host);
ByteData var3 = ByteData(17);
ByteData? var4 = ByteData(10);
Int8List var5 = new Int8List(46);
Int8List? var6 = Int8List.fromList(Uint16List(30));
Uint8List var7 = Uint8List(1);
Uint8List? var8 = Uint8List(40);
Uint8ClampedList var9 = Uint8ClampedList.fromList(Uint8List.fromList(Uint32List(45)));
Uint8ClampedList? var10 = Uint8ClampedList.fromList(Uint32List.fromList(Uint16List(0)));
Int16List var11 = Int16List.fromList(Uint8ClampedList.fromList(Uint8List.fromList(<int>[6442450943, -4294967295])));
Int16List? var12 = Int16List.fromList(Int64List(29));
Uint16List var13 = Uint16List(11);
Uint16List? var14 = Uint16List.fromList(Int8List(46));
Int32List var15 = Int32List.fromList(<int>[...<int>[49, 9007199254740992, 0, -70, 7], -14]);
Int32List? var16 = Int32List(37);
Uint32List var17 = Uint32List.fromList(Uint8ClampedList.fromList(Int16List(31)));
Uint32List? var18 = new Uint32List(38);
Int64List var19 = Int64List.fromList(Int8List.fromList(Uint16List(45)));
Int64List? var20 = Int64List(36);
Uint64List var21 = Uint64List(2);
Uint64List? var22 = Uint64List(36);
Float32List var23 = Float32List(32);
Float32List? var24 = new Float32List(49);
Float64List var25 = Float64List.fromList(Float32List(46));
Float64List? var26 = Float64List(23);
Float32x4List var27 = Float32x4List(49);
Float32x4List? var28 = Float32x4List(10);
Int32x4List var29 = Int32x4List(39);
Int32x4List? var30 = Int32x4List(20);
Float64x2List var31 = Float64x2List(39);
Float64x2List? var32 = Float64x2List(46);
Float32x4 var33 = Float32x4.fromFloat64x2(Float64x2.fromFloat32x4(Float32x4.zero()));
Float32x4? var34 = Float32x4.splat(0.5150482749762115);
Int32x4 var35 = Int32x4.fromFloat32x4Bits(Float32x4.fromFloat64x2(Float64x2(0.9179338576968821, 0.28512673660208787)));
Int32x4? var36 = Int32x4(37, 32, 36, 23);
Float64x2 var37 = Float64x2.splat(0.9846756315832392);
Float64x2? var38 = Float64x2.fromFloat32x4(Float32x4.splat(0.18649366517411625));
Deprecated var39 = Deprecated('QlPRYBQ');
Deprecated? var40 = Deprecated('\u2665w');
bool var41 = true;
bool? var42 = true;
double var43 = 0.34828693841720215;
double? var44 = 0.33627396359612693;
Duration var45 = Duration();
Duration? var46 = new Duration();
Error var47 = Error();
Error? var48 = Error();
AssertionError var49 = new AssertionError(3);
AssertionError? var50 = AssertionError(42);
TypeError var51 = TypeError();
TypeError? var52 = TypeError();
ArgumentError var53 = ArgumentError.value(4, '2rZ', 4);
ArgumentError? var54 = ArgumentError.value(17, 'uZPb1', 26);
RangeError var55 = RangeError(5);
RangeError? var56 = RangeError(3);
IndexError var57 = IndexError(22, 25, 'y', 'WILS6', 26);
IndexError? var58 = IndexError.withLength(0, 12);
UnsupportedError var59 = UnsupportedError('zys&mF');
UnsupportedError? var60 = UnsupportedError('Z\u2665dvI');
UnimplementedError var61 = UnimplementedError('Idz3z');
UnimplementedError? var62 = UnimplementedError('\u{1f600}VBP');
StateError var63 = StateError('4Oz');
StateError? var64 = StateError('W4GC');
ConcurrentModificationError var65 = ConcurrentModificationError(12);
ConcurrentModificationError? var66 = ConcurrentModificationError(43);
StackOverflowError var67 = StackOverflowError();
StackOverflowError? var68 = StackOverflowError();
Exception var69 = Exception(35);
Exception? var70 = Exception(3);
FormatException var71 = FormatException('', 49, 45);
FormatException? var72 = FormatException('XCvn8ux', 49, 46);
IntegerDivisionByZeroException var73 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var74 = IntegerDivisionByZeroException();
int var75 = 10;
int? var76 = -56;
Null var77 = null;
Null? var78 = null;
num var79 = 0.8274536617976308;
num? var80 = 9007199254740991;
RegExp var81 = RegExp('MtVGP');
RegExp? var82 = RegExp('KsD5iT');
String var83 = '';
String? var84 = 'oTz\u{1f600}7w ';
Runes var85 = Runes('0');
Runes? var86 = Runes('');
RuneIterator var87 = new RuneIterator('mmn');
RuneIterator? var88 = RuneIterator.at('krw!1', 6);
StringBuffer var89 = StringBuffer(32);
StringBuffer? var90 = StringBuffer(35);
Symbol var91 = Symbol('5ku');
Symbol? var92 = new Symbol('6B!!a9(');
List<bool> var93 = <bool>[false, true];
List<bool>? var94 = <bool>[true, false, true, true, true, false];
List<double> var95 = Float64List(44);
List<double>? var96 = Float32List(39);
List<int> var97 = Int8List.fromList(Uint16List(36));
List<int>? var98 = Int16List(6);
List<String> var99 = <String>['aI\u{1f600}', '', 'LPW', 'NI-v)+2'];
List<String>? var100 = <String>['ET', 'SF@lCi', 'ua-L0W\u{1f600}', 'bP\u2665', '\u{1f600}GKgl'];
Set<bool> var101 = <bool>{false, true};
Set<bool>? var102 = <bool>{false, true, true};
Set<double> var103 = <double>{0.4828040998595998, 0.007971326125417177, 0.13987759343474016, 0.6821835708273161, 0.9328355668455842};
Set<double>? var104 = <double>{0.550423760779077};
Set<int> var105 = <int>{31, for (int loc0 in <int>{9, -63, 38, 9007199254740991, 4})
32, for (int loc0 = 0;
loc0 < 3;loc0++)
-21, 1};
Set<int>? var106 = <int>{4294967295};
Set<String> var107 = <String>{''};
Set<String>? var108 = <String>{'Tm\u{1f600}', 'Y', ''};
Expando<bool> var109 = Expando<bool>('zf\u26655hb+');
Expando<bool>? var110 = Expando<bool>('\u26651fx4T');
Expando<double> var111 = Expando<double>('!');
Expando<double>? var112 = Expando<double>('g2C0X');
Expando<int> var113 = Expando<int>('c&jV7');
Expando<int>? var114 = Expando<int>('D');
Expando<String> var115 = Expando<String>('Ca');
Expando<String>? var116 = Expando<String>(')');
WeakReference<bool> var117 = WeakReference<bool>(true);
WeakReference<bool>? var118 = WeakReference<bool>(true);
WeakReference<double> var119 = new WeakReference<double>(0.6113011031223012);
WeakReference<double>? var120 = WeakReference<double>(0.8975294493885513);
WeakReference<int> var121 = WeakReference<int>(15);
WeakReference<int>? var122 = WeakReference<int>(8);
WeakReference<String> var123 = WeakReference<String>('6Jg');
WeakReference<String>? var124 = WeakReference<String>('');
Map<bool, bool> var125 = <bool,bool>{
  false : true,
  false : true,
  false : false,
  true : false,
  true : false
};
Map<bool, bool>? var126 = <bool,bool>{
  false : true,
  false : true,
  false : false,
  true : false,
  false : true,
  true : false
};
Map<bool, double> var127 = <bool,double>{
  true : 0.9678658630928748,
  true : 0.037297536305679335
};
Map<bool, double>? var128 = <bool,double>{
  false : 0.37512987225566086
};
Map<bool, int> var129 = <bool,int>{
  false : -48,
  false : -2147483649
};
Map<bool, int>? var130 = <bool,int>{
  true : 49,
  true : 42,
  false : -77
};
Map<bool, String> var131 = <bool,String>{
  false : 'hT\u2665Ed',
  false : 'FC',
  true : ' w50G',
  false : 'g\u{1f600}IzUs',
  true : 'fxV\u{1f600}m(4'
};
Map<bool, String>? var132 = <bool,String>{
  false : '',
  false : 'ptb4Pj',
  false : 'c'
};
Map<double, bool> var133 = <double,bool>{
  0.9931450845600538 : true,
  0.6270542207995896 : false,
  0.7005606836088945 : true,
  0.7171631778719123 : false,
  0.9738783612538964 : false,
  0.5887473784921059 : false
};
Map<double, bool>? var134 = <double,bool>{
  0.9964190969718852 : false,
  0.38076196960443964 : true,
  0.624121034072614 : true,
  0.6433291894505756 : false,
  0.5754904422872348 : false,
  0.32995027250935427 : false
};
Map<double, double> var135 = <double,double>{
  0.6829710499899664 : 0.9745592746072739
};
Map<double, double>? var136 = <double,double>{
  0.2726491136966941 : 0.03747835477933348,
  0.21825493894281278 : 0.3406810531797104,
  0.8781276430347701 : 0.10241071004091429,
  0.2737351241577616 : 0.46211958501150785,
  0.5367250510063083 : 0.6195035984188249
};
Map<double, int> var137 = <double,int>{
  0.8265463481019302 : -95,
  0.934052175458332 : -48,
  0.09642649610739673 : -16,
  0.012309839061745653 : -91,
  0.619888355983981 : 18,
  0.5422525003026462 : -81
};
Map<double, int>? var138 = <double,int>{
  0.7025346674875832 : -6,
  0.02385920578473999 : 20,
  0.545311364859252 : 45,
  0.7312822581356107 : -31,
  0.08422557032760614 : 2147483648
};
Map<double, String> var139 = <double,String>{
  0.3845159571315183 : 'QSX(Oc',
  0.8223407263346731 : 'EGaDn',
  0.31084585364971473 : 'yfxS\u{1f600}',
  0.36692997700158236 : 'x&@'
};
Map<double, String>? var140 = <double,String>{
  0.3309787530335905 : 'hTvC',
  0.7796999203894189 : 'E',
  0.6527854562872843 : 'U53',
  0.9479296094939297 : 'OV',
  0.5040306121978981 : '\u{1f600}C7'
};
Map<int, bool> var141 = <int,bool>{
  45 : false,
  2 : true,
  -63 : false,
  -80 : false,
  46 : false
};
Map<int, bool>? var142 = <int,bool>{
  48 : false,
  -60 : true,
  8 : true
};
Map<int, double> var143 = <int,double>{
  8 : 0.1055727341489483
};
Map<int, double>? var144 = <int,double>{
  8 : 0.44386136251851127,
  -73 : 0.44802095318289814
};
Map<int, int> var145 = <int,int>{
  -17 : 25
};
Map<int, int>? var146 = <int,int>{
  42 : 17,
  -78 : -5
};
Map<int, String> var147 = <int,String>{
  ...<int,String>{
    -39 : 'yq',
    23 : 'zVi4Y',
    8 : '',
    -4294967296 : 'o5r\u2665s'
  }
};
Map<int, String>? var148 = <int,String>{
  if (true)  39 : 'O4a!#k'
  else   32 : 'e',
  39 : '0Q',
  ...<int,String>{
    -5 : 'eq',
    -73 : '+IU\u{1f600}tli',
    40 : 'G#+TH'
  },
  5 : ' X',
  42 : 'Wrz5!r7'
};
Map<String, bool> var149 = <String,bool>{
  '' : true,
  'u' : false
};
Map<String, bool>? var150 = <String,bool>{
  '' : true,
  'Sd&\u2665H' : false,
  '#' : false
};
Map<String, double> var151 = <String,double>{
  '+rm7n' : 0.4772361371398942,
  'l!vC' : 0.4378528957694957
};
Map<String, double>? var152 = <String,double>{
  'bX&kLQ+' : 0.22695026951551445,
  'JJi' : 0.034642075549480955,
  '3' : 0.6557090794318434
};
Map<String, int> var153 = <String,int>{
  'wJd\u{1f600}' : 8589934591,
  'T3I' : 2147483649,
  'xGJ)3' : -80,
  'PLc7\u2665D' : -53,
  '5gr' : 8589934591
};
Map<String, int>? var154 = <String,int>{
  'm(@3xY' : -40,
  '' : -64,
  'Uw' : 4294967296
};
Map<String, String> var155 = <String,String>{
  'vro' : 'WCVr',
  '\u2665VmCsIr' : 'l#KV+\u{1f600}W',
  'NE\u{1f600}j jt' : '9ex',
  '6cbML' : ')k',
  'q2(' : '',
  'd\u2665GHeu' : 'moA'
};
Map<String, String>? var156 = <String,String>{
  'aprui-' : '\u2665'
};
MapEntry<bool, bool> var157 = MapEntry<bool, bool>(false, true);
MapEntry<bool, bool>? var158 = MapEntry<bool, bool>(true, true);
MapEntry<bool, double> var159 = MapEntry<bool, double>(false, 0.6634085449367985);
MapEntry<bool, double>? var160 = MapEntry<bool, double>(false, 0.6375180503266625);
MapEntry<bool, int> var161 = MapEntry<bool, int>(true, 0);
MapEntry<bool, int>? var162 = MapEntry<bool, int>(false, 5);
MapEntry<bool, String> var163 = MapEntry<bool, String>(true, 'HgJdCv');
MapEntry<bool, String>? var164 = MapEntry<bool, String>(true, 'sBu');
MapEntry<double, bool> var165 = MapEntry<double, bool>(0.5924478176896094, false);
MapEntry<double, bool>? var166 = MapEntry<double, bool>(0.45960284828851605, true);
MapEntry<double, double> var167 = MapEntry<double, double>(0.0834165420178391, 0.3098693072495985);
MapEntry<double, double>? var168 = MapEntry<double, double>(0.19601267098763053, 0.017220046467413153);
MapEntry<double, int> var169 = MapEntry<double, int>(0.8540522114139552, 30);
MapEntry<double, int>? var170 = MapEntry<double, int>(0.6441875811208871, 46);
MapEntry<double, String> var171 = MapEntry<double, String>(0.7751122041290281, 'tk\u2665J');
MapEntry<double, String>? var172 = MapEntry<double, String>(0.9993381193647863, 'ck6fwA');
MapEntry<int, bool> var173 = MapEntry<int, bool>(9, false);
MapEntry<int, bool>? var174 = MapEntry<int, bool>(14, false);
MapEntry<int, double> var175 = MapEntry<int, double>(15, 0.9179023341979444);
MapEntry<int, double>? var176 = MapEntry<int, double>(26, 0.7443769286646312);
MapEntry<int, int> var177 = MapEntry<int, int>(21, 40);
MapEntry<int, int>? var178 = MapEntry<int, int>(44, 16);
MapEntry<int, String> var179 = MapEntry<int, String>(5, 'Qy!Zt');
MapEntry<int, String>? var180 = MapEntry<int, String>(1, '6\u{1f600}');
MapEntry<String, bool> var181 = MapEntry<String, bool>('\u{1f600}kme', true);
MapEntry<String, bool>? var182 = MapEntry<String, bool>('Ai', false);
MapEntry<String, double> var183 = MapEntry<String, double>('v\u2665zvdq', 0.15514893500842597);
MapEntry<String, double>? var184 = MapEntry<String, double>('wZ', 0.5442295254870958);
MapEntry<String, int> var185 = MapEntry<String, int>('zN\u{1f600}', 10);
MapEntry<String, int>? var186 = MapEntry<String, int>('jdgW', 40);
MapEntry<String, String> var187 = MapEntry<String, String>('', 'ARd\u2665ad');
MapEntry<String, String>? var188 = MapEntry<String, String>('a!xw )!', 'Vs0');

@pragma("vm:entry-point")
Int32x4List? foo0(Exception? par1, StringBuffer? par2, int par3){
  if (par3 >= 6) {
    return var30;
  }(((var11 + Uint64List.fromList(Uint16List.fromList(Int16List.fromList(Int16List(1)))))).add((Int32x4.zxzz as int)));
  var10 = Uint8ClampedList.fromList(Int64List.fromList(Int16List.fromList(Uint8ClampedList.fromList(Uint8List.fromList(Int8List.fromList(Int32List.fromList(Int16List.fromList(Uint8List(12)))))))));  return ((new Int32x4List(22)).sublist(5, 4294967297));
}

@pragma("vm:entry-point")
@pragma("vm:never-inline")
Map<double, int> foo1(MapEntry<double, int>? par1){
  return var137;
}

@pragma("vm:entry-point")
@pragma("vm:prefer-inline")
Map<double, bool>? foo2(StateError? par1){
  /*
   * Multi-line
   * comment.
   */
  for (int loc0 = 0;loc0 < 39;loc0++){
    var14 = ((var13).sublist((Int32x4.wwwy as int), -13));
  }  return var134;
}

@pragma("vm:always-consider-inlining")
Map<int, double> foo3(Expando<bool> par1){
  var18 = Uint32List(3);  return <int,double>{
    var75 : var23[(--var75)]!,
    (-97 ^ var145[30]!) : var135[0.5766051706358619]!,
    (~((Float32x4.yzzx as int))) : (var41 ? (ln2 as double) : var43)
  };
}

extension fooE0 on Map<bool, bool> {
  Uint8List foo0_Extension0(Expando<double> par1, RuneIterator? par2, RangeError? par3, int par4){
    if (par4 >= 7) {
      return (base64Decode(var83));
    }    try {
      if (var125[var109[(var21[var75]! & (-((--var75))))]!]!) {
        var132 = var132;
      } else {
        print(IndexError.withLength(44, 23));
        return var7;
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      try {
        var120 ??= WeakReference<double>(0.30831837540951346);
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        // Single-line comment.
        var1 = var1;
      } finally {
        throw <bool,int>{
          var141[((((false ? -66 : (-(var43))) % var75) ~/ 10) | var75)]! : var129[false]!,
          (!((Duration() <= var45))) : var15[(--var75)]!
        };
      }
      if ((!(var41))) {
        var117 = WeakReference<bool>(true);
        if ((!(var93[(++var75)]!))) {
          var12 = Int16List(29);
        }
      } else {
        try {
          var89 = var89;
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var32 = Float64x2List(4);
        }
        var27 = var27;
      }
    } finally {
      for (double loc0 in Float64List(6)){
        var102 = <bool>{true, (!(false)), false, var41};
      }
    }
    switch ((var5[var5[var9[var75]!]!]! >> (-(((false ? var75 : var75) ^ (var41 ? (~((var125[var41]! ? (-49 ?? var7[var75]!) : 9007199254740992))) : -93)))))){
      case 1781377509: {
        if (true) {
          var37 = var37;
          for (int loc0 = 0;loc0 < 37;loc0++){
            // Single-line comment.
            return var7;
          }
        }
        break;
      }
      case 1781377513: {
        if (var41) {
          throw UnimplementedError('QVoN78');
        }
        break;
      }
      default: {
        var48 = new StackOverflowError();
        break;
      }
    }    return ((!((var43 <= var79))) ? (((var81).isMultiLine) ?     (var125).foo0_Extension0(var111, (false ? RuneIterator.at('\u2665-us', 30) : ((var93[var75]! ? var41 : false) ? var88 : RuneIterator.at('u3CS33', 33))), IndexError(31, 45, 'o', 'USDu ', 32), par4 + 1) : var7) :     var125.foo0_Extension0(var111, var88, ((false | var133[(double.parse((((!(true)) ? var41 : var109[16]!) ? (false ? var147[(DateTime.tuesday as int)]! : var147[var75]!) : '')) as double)]!) ? IndexError(26, 46, 'A2V&\u2665nk', 'c', 0) : var57), par4 + 1));
  }


}

extension fooE1 on ByteData {
  @pragma("vm:prefer-inline")
  num foo1_Extension0(int par1, Null? par2, Map<int, int>? par3){
    for (int loc0 in Uint8List.fromList(Uint16List(30))){
      {
        int loc1 = 9;
        while (--loc1 > 0){
          if (true) {
            /**
             ** Multi-line
             ** documentation comment.
             */
            throw Float64x2List(30);
          }
        }
      }
      switch (var129[var41]!){
        case 1886890985: {
          continue;

          break;
        }
        case 1886890989: {
          {
            MapEntry<int, double>? loc1 = var176;
((var13).clear());
          }
          break;
        }
        default: {
          try {
            var140 = <double,String>{
              0.8657252886112957 : (var84 ?? 'Ja KN@U'),
              0.5012855520655418 : 'o',
              (-(0.16990129960205413)) : var83
            };
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            var23 = (var93[loc0]! ? Float32List(38) : (var109[(loc0 ^ (var43 ~/ 0.5914236724278562))]! ? Float32List(3) : var23));
            {
              int loc1 = 29;
              while (--loc1 > 0){
                return ((((true ^ (true || false)) ? ((((Map<int, String>.unmodifiable((Map<int, String>.of(var147))))).isNotEmpty) ?? var93[(loc0--)]!) : var41) & var125[((-((true ? -11 : loc0))) >= 0.10041699996890763)]!) ? -46 : (var41 ? 0.9080613727683347 : (((var29[(false ? (-39 >>> var129[var41]!) : (Duration.millisecondsPerHour as int))]!).flagY) ? -39 : var79)));
              }
            }
          } finally {
            return 1;
          }
          break;
        }
      }
    }
    // Single-line comment.
    print(null);    return var43;
  }

  @pragma("vm:never-inline")
  MapEntry<int, double> foo1_Extension1(List<int>? par1, MapEntry<double, int> par2, MapEntry<int, double>? par3, int par4){
    if (par4 >= 7) {
      return var175;
    }    /*
     * Multi-line
     * comment.
     */
    throw (var19 ?? Int32List(38));
  }


}

extension fooE2 on FormatException {
  @pragma("vm:always-consider-inlining")
  Uint8ClampedList foo2_Extension0(Uint64List? par1){
    var21 = var21;
    throw (true ? MapEntry<double, double>(0.8355436260586766, 0.6857990935697567) : MapEntry<double, double>(0.5826802731168655, 0.5438897327040486));
  }

  @pragma("vm:always-consider-inlining")
  @pragma("vm:never-inline")
  Float64x2? foo2_Extension1(Int32x4List par1, int par2){
    if (par2 >= 19) {
      return Float64x2.zero();
    }    {
      int loc0 = 0;
      do {
        for (double loc1 in Float32List(33)){
          var26 = Float64List(19);
        }
        /// Single-line documentation comment.
        {
          Set<int> loc1 = ((<int>{          for (int loc2 in <int>{(-((~(-87)))), var19[(-(loc0))]!, 32})
4294967295, -93, (~((Float32x4.wxxy as int))),           for (int loc2 in <int>[-38])
((var79 == <double,int>{
            var43 : var153[((MapEntry<int, String>(22, '')).toString())]!
          }) ? (false ? var15[(var11[var75]! ^ (false ? -41 : -23))]! : (++var75)) : (true ? 48 : (var41 ? (Int32x4.xwzy as int) : -91))), ((!((!((((var125[true]! ? var81 : var81)).isMultiLine))))) ? (var75--) : (~(12)))}).difference(<int>{          if (var41)var153[var99[(++var75)]!]!
          else -74, var21[((((false ? var149[var115[-45]!]! : var41) ? (Duration() ?? new Duration()) : var45) <= var45) ? (--var75) : loc0)]!, (var41 ? 35 : var137[(var79 / 0.7346186531907897)]!), (var125[var133[var151[var83]!]!]! ? (-((++var75))) : loc0), (Duration.microsecondsPerMillisecond as int)}));
          /**
           ** Multi-line
           ** documentation comment.
           */
          break;

        }
      } while (++loc0 < 47);
    }

    return var38;
  }


}

extension fooE3 on ByteData {
  @pragma("vm:always-consider-inlining")
  Map<bool, double> foo3_Extension0(Error? par1, Duration? par2, MapEntry<String, bool>? par3){
((var89).clear());    return <bool,double>{
      (((var75).isOdd) ? false : (false ? ((var45 + new Duration()) > Duration()) : (!(false)))) : (-(var43)),
      var141[((var75 > var79) ? var15[11]! : (var75 ^ (~(13))))]! : (double.parse('Rc-') as double),
      false : var43,
      ((((var35 ^ var29[var75]!) + ((var33).lessThanOrEqual(((Int32x4.bool(false, false, false, true)).select(var33, var33)))))).flagZ) : ((var31[2147483647]!).x as double),
      (var79 >= (var93[-74]! ? (-(var43)) : (var41 ? -94 : (var75 - var43)))) : (true ? (-(var43)) : 0.47604681839886887),
      (!((var41 || false))) : (var41 ? 0.1123809356808354 : var111[((Float32x4.wyzz as int) & (--var75))]!)
    };
  }

  @pragma("vm:never-inline")
  Map<int, double> foo3_Extension1(Error? par1, Uint16List par2, Uint16List? par3){
    var182 ??= MapEntry<String, bool>('S1Z', true);    return <int,double>{
      -55 : (var43 * -18),
      -93 : (var44 ?? var25[(var75++)]!),
      (~((DateTime.daysPerWeek as int))) : ((-(0.48137447406180267)) + (var125[(!(true))]! ? 4 : var79))
    };
  }

  @pragma("vm:never-inline")
  AssertionError? foo3_Extension2(Runes? par1, MapEntry<String, bool>? par2){
    for (int loc0 = 0;loc0 < 49;loc0++){
      break;

    }
((((false ? Int32List.fromList(Uint16List(42)) : var9) + Int32List(43))).add((-(var75))));    return var50;
  }


}

extension fooE4 on MapEntry<int, double> {
  bool? foo4_Extension0(StringBuffer? par1, Expando<String>? par2, Runes? par3){
    var175 = MapEntry<int, double>(19, 0.27117886879613207);
    try {
      throw MapEntry<String, String>('QK2', '8O\u{1f600}q3uN');
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      throw var23;
    }    return (((RuneIterator('K &730')).movePrevious()) ? (('wSD1F)').isNotEmpty) : (((((true ? true : false) ? false : (null ?? var41)) ?? var141[4294967296]!) ?? ((false ? var42 : var42) ?? true)) ?? (var149[var83]! ? false : (var41 ? ((RuneIterator.at('', 20)).moveNext()) : var41))));
  }

@pragma('pW')
  Expando<bool>? foo4_Extension1(StateError par1, double par2, int par3){
    if (par3 >= 30) {
      return Expando<bool>('G');
    }    var125.forEach((loc0, loc1){
      print((('\u2665i' == (var41 ? var167 : (var125[((var75 > 0.08879896874442728) && ((var155[var83]!).isEmpty))]! ? var49 : loc1))) ? var1 : (Endian.host)));
    });
    {
      int loc0 = 7;
      while (--loc0 > 0){
        return         var175.foo4_Extension1(new StateError('s1u1u\u2665o'), (-((-(0.9064943038899179)))), par3 + 1);
      }
    }    return     var175.foo4_Extension1(StateError('TxSv'), var127[(var79 == var83)]!, par3 + 1);
  }


}

mixin class X0 {
  List<bool>? fld0_0 = <bool>[true];
  MapEntry<int, bool>? fld0_1 = MapEntry<int, bool>(27, true);

  @pragma("vm:entry-point")
  RangeError foo0_0(RangeError par1, MapEntry<String, bool> par2, Int32x4List par3){
    {
      Exception? loc0 = IntegerDivisionByZeroException();
      var102 = <bool>{(!(true)), (var41 ? (((RuneIterator.at('\u2665@zE\u2665', 17)).movePrevious()) ?? var133[(      var3.foo1_Extension0(var9[-32]!, null, var146) / var43)]!) : (!((((-(var45)) > Duration()) ? var41 : var41))))};
    }
    print(var49);    return var57;
  }

  @pragma("vm:never-inline")
  Duration foo0_1(MapEntry<String, double>? par1, Runes? par2, Expando<bool>? par3, int par4){
    if (par4 >= 48) {
      return (((var143[var75]!).isFinite) ? ((var45 + (var45 + new Duration())) - var45) : Duration());
    }    switch ((~(var75))){
      case 3001070799: {
        var148 = <int,String>{
          if (((true ? false : var149[var147[-32]!]!) ? ((var41 ? false : false) && (false ? var41 : var149[(false ? 'OKL' : '\u{1f600}\u{1f600}F')]!)) : (Duration() < (-(Duration())))))          var7[var15[1]!]! : ((var125[var41]! ? '-p' : var84) ?? var139[(var41 ? 0.5473327427359639 : var43)]!)
          else           (~((Float32x4.zyzy as int))) : ((var143[13]!).toString()),
          var153[var99[(Float32x4.xwxw as int)]!]! : 'O\u2665Q',
          -17 : (((-(          (var3).foo1_Extension0((var13[(Int32x4.wwzx as int)]! | (var75++)), null, <int,int>{
            var75 : 4294967297
          }))) >=           var3.foo1_Extension0(-40, null, var146)) ? var83 : (true ? var83 : (base64UrlEncode((Uint64List(20) + var7))))),
          ((false ? (('Z').isEmpty) : (((var43 + (-(47))) % var79) >= 0.12090379145583352)) ? (DateTime.sunday as int) : -51) : 'z3Z\u{1f600}H\u{1f600}',
          (unicodeBomCharacterRune as int) : 'b\u2665DGWD',
          (~((var19[(-80 & 4294967296)]! | var9[(true ? 20 : var153[var115[28]!]!)]!))) : '7k1Zn'
        };
        break;
      }
      case 3001070805: {
        var169 = (((RuneIterator('8h')).moveNext()) ? MapEntry<double, int>(0.8859037583181463, 49) : MapEntry<double, int>(0.798717774038254, 31));
        break;
      }
      case 3001070811: {
        var187 = MapEntry<String, String>('', 'VGJc5&v');
        break;
      }
    }    return var45;
  }

  List<double>? foo0_2(WeakReference<int> par1, int par2){
    if (par2 >= 4) {
      return var95;
    }    {
      int loc0 = 21;
      while (--loc0 > 0){
        try {
          {
            int loc1 = 0;
            do {
              var137 = <double,int>{
                var23[(Float32x4.xyxx as int)]! : 44,
                ((var149['Dz5!sE']! ? var25[(--var75)]! : (false ? ((!(var109[var17[-0]!]!)) ? (0.43438883833323727 ?? 0.3485522509034219) : (tan(var111[-55]!) as double)) : 0.5761247886919464)) % (-(0.09503934477836384))) : (-((~((~(34)))))),
                (-((true ? (var41 ? var127[var41]! : 0.5964330828564669) : 0.39797272664708605))) : (Int32x4.ywww as int),
                var43 : -73,
                ((((false ? ((var147).isNotEmpty) : true) ? var37 : Float64x2.splat(0.38873368896386395))).y as double) : loc1,
                var43 : (Int32x4.xyxy as int),
                var135[var135[var135[0.8903292099439604]!]!]! : (Float32x4.ywwz as int)
              };
            } while (++loc1 < 31);
          }

        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var147 = <int,String>{
            for (int loc1 in <int>[            ...<int>[-17, (-62 | var129[var125[((-(-6)) < 27)]!]!)], (var15[((var149[var83]! ? 30 : -58) ^ (++var75))]! | (Int32x4.xwxx as int)),             if (var93[(++var75)]!)(Int32x4.yzww as int)
            else -55,             for (int loc2 in <int>{15, (-((var75--))), -89, -91})
(var125[var41]! ? var113[-14]! : -1),             ...<int>[11, (((~((~(-55)))) << (++var75)) << ((!(var141[var75]!)) ? 5 : (~(var13[-84]!)))), (Float32x4.xyyw as int), var153['f']!], (-24 ~/ (-(-33)))])
            for (int loc2 = 0;
loc2 < 10;loc2++)
            var11[var145[48]!]! : 'f4Tj'
          };
          var130 = <bool,int>{
            (var109[-19]! ? (new Symbol('W\u2665K#Nw') == par1) : ((0.49944349690062717).isNaN)) : (-((var75++)))
          };
        }
      }
    }
    return     foo0_2((var41 ? par1 : WeakReference<int>(40)), par2 + 1);
  }

@override
  @pragma("vm:always-consider-inlining")
  Error? call(Float64x2List? par1, MapEntry<double, bool> par2, int par3, int par4){
    if (par4 >= 18) {
      return ConcurrentModificationError(42);
    }    /// Single-line documentation comment.
    switch ((par3++)){
      case 3569717970: {
        for (int loc0 in Int8List(29)){
          var36 ??= Int32x4.fromFloat32x4Bits(Float32x4.zero());
        }
        break;
      }
      case 3569717971: {
        print(new Symbol('a1\u2665GKOi'));
        break;
      }
      default: {
        throw var71;
        break;
      }
    }    return UnimplementedError('oO\u{1f600}');
  }

  void run() {
    var157 = (((<int,String>{
      -49 : 'fQ',
      -27 : 'n',
      35 : '@\u{1f600}jP5Dz',
      -13 : 'z2F7'
    }).isEmpty) ? MapEntry<bool, bool>(true, false) : (false ? MapEntry<bool, bool>(true, false) : MapEntry<bool, bool>(true, false)));
    return;

  }
}

extension XE0 on X0 {
  @pragma("vm:always-consider-inlining")
@pragma('')
  MapEntry<bool, bool> foo0_Extension0(Float64x2? par1, int par2){
    if (par2 >= 16) {
      return MapEntry<bool, bool>(false, false);
    }    throw ((var37).min(Float64x2.splat(0.2273155369208556)));
  }

  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  Float32x4 foo0_Extension1(UnimplementedError? par1, Map<int, int> par2, ByteData? par3){
    for (int loc0 = 0;loc0 < 27;loc0++){
((<int,String>{
        0 : '5WJI\u{1f600}',
        (true ? var75 : -40) : var131[var125[false]!]!
      }).addAll((Map<int, String>.unmodifiable(<int,String>{
        -15 : (((0.7815116531392868 * var75) >= (-(-18))) ? var83 : (var84 ?? var83)),
        var153[' wG']! : var83
      }))));
      var119 = var119;
    }    return var33;
  }


}

class X1 extends X0 {
  UnsupportedError fld1_0 = UnsupportedError('8QFhD');
  int? fld1_1 = 8589934591;

  RangeError foo0_0(RangeError par1, MapEntry<String, bool> par2, Int32x4List par3){
    {
      int loc0 = 2;
      while (--loc0 > 0){
        /// Single-line documentation comment.
        for (Int32x4 loc1 in Int32x4List(39)){
          if ((!((((Float32x4.xyyz as int)).isEven)))) {
            var153 = <String,int>{
              ((var49).toString()) : (var141[19]! ? (++var75) : var153[var115[(Int32x4.xwzz as int)]!]!)
            };
          }
          var116 = Expando<String>('yAbY');
        }
        switch ((((!((bool.fromEnvironment(var83)))) ^ (!(var125[var133[var111[loc0]!]!]!))) ? loc0 : (-43 ?? (-(28))))){
          case 1436627460: {
            var12 = Int16List.fromList(Int64List(32));
            break;
          }
          case 1436627468: {
            var138 = <double,int>{
              (((-(Float32x4.zero()))).w as double) : (false ? (-((loc0 >> 6442450943))) : (var75++))
            };
            break;
          }
          default: {
            break;

            break;
          }
        }
      }
    }
    var155.forEach((loc0, loc1){
      throw new MapEntry<double, double>(0.9164415866001595, 0.7614226366339466);
    });    return RangeError(48);
  }

  Int32x4List? foo1_0(int par1){
    if (par1 >= 30) {
      return Int32x4List(20);
    }    if (((((ArgumentError.notNull('\u{1f600}udw35')).toString())).isEmpty)) {
      // Single-line comment.
      {
        int loc0 = 22;
        while (--loc0 > 0){
          break;

        }
      }
    }
    switch (((((-47).isOdd) ? (-(var75)) : (false ? 33 : 43)) | (var75--))){
      case 3190215996: {
((var147).addAll(((var41 ? ((12).isOdd) : true) ? var147 : (var41 ? var147 : <int,String>{
          (var75++) : var83
        }))));
        break;
      }
      case 3190215997: {
        var148 = (Map<int, String>.identity());
        break;
      }
      default: {
        switch (((var75--) << -13)){
          case 559625744: {
            if (var41) {
              var80 = ((-(              (var3).foo1_Extension0(4294967296, null, var146))) %               var3.foo1_Extension0((true ? var9[(~((Int32x4.xwzx as int)))]! : -41), null, var146));
            } else {
              var60 = new IntegerDivisionByZeroException();
              print(MapEntry<bool, double>(false, 0.33420873980377286));
            }
            break;
          }
          case 559625750: {
            // Single-line comment.
            var13 = Uint16List.fromList(Uint8ClampedList(19));
            break;
          }
          case 559625756: {
            var123 = WeakReference<String>('d');
            break;
          }
        }
        break;
      }
    }    return     foo1_0(par1 + 1);
  }

  @pragma("vm:prefer-inline")
  RegExp foo1_1(List<int>? par1, Int64List par2, Expando<bool>? par3){
    throw Uint8ClampedList(26);
  }

@override
  @pragma("vm:prefer-inline")
  Error? call(Float64x2List? par1, MapEntry<double, bool> par2, int par3, int par4){
    if (par4 >= 30) {
      return UnsupportedError('\u{1f600}1V');
    }(((List<int>.empty())).clear());
    var33 -= (((true ? ((-((var41 ? var33 : Float32x4.fromFloat64x2(Float64x2.zero())))) * Float32x4(0.019136196644965908, 0.10931203553120905, 0.7757726727835178, 0.9100508457849833)) : Float32x4.zero()) + var27[var75]!) * (-((-((-(var33)))))));    return     X1()(var32, MapEntry<double, bool>(0.2588168148143358, false), (~((++var75))), par4 + 1);
  }

  void run() {
    super.run();
    for (int loc0 = 0;loc0 < 37;loc0++){
      return;

    }
    {
      int loc0 = 0;
      do {
        {
          Map<String, double> loc1 = <String,double>{
            'ROSo\u2665(' : 0.2128568526158584,
            '\u2665SOenmG' : 0.027251809772650848,
            '#w1VaS5' : 0.6784349547810953,
            '1H)kOv' : 0.9572879305884368,
            'H\u2665' : 0.06550107612044365,
            '' : 0.10175185725150293
          };
          var131[(!(var93[(~(29))]!))] = 'Ib3\u{1f600}s8p';
          return;

        }
      } while (++loc0 < 35);
    }

  }
}

extension XE1 on X1 {
  @pragma("vm:prefer-inline")
  Runes? foo1_Extension0(UnsupportedError? par1, Error? par2, List<int>? par3){
    {
      int loc0 = 22;
      while (--loc0 > 0){
        switch (loc0){
          case 972563095: {
            var137.forEach((loc1, loc2){
              /// Single-line documentation comment.
              var67 = StackOverflowError();
              var155.forEach((loc3, loc4){
                var50 ??= ((((((!(false)) ? RuneIterator.at('\u2665adC(', 14) : RuneIterator.at('wWjp', 42))).moveNext()) ? (var41 ? (((false ? var83 : var83)).isEmpty) : true) : ((var87).movePrevious())) ?                 fooE3(var3).foo3_Extension2((('hQTWy').runes), MapEntry<String, bool>('2', false)) : (true ? var50 : var50));
                {
                  Map<String, String> loc5 = <String,String>{
                    'DC3f&' : 'EV#Pz#T',
                    '\u{1f600}9' : 'eA'
                  };
                  var28 = Float32x4List(25);
                }
              });
            });
            break;
          }
          case 972563105: {
            var150 = <String,bool>{
              var115[(RangeError.checkNotNegative(var129[false]!, var84, '\u{1f600}J!') as int)]! : ((var43).isNaN),
              ((var41 ? true : (var79 > 0.9334324961541381)) ? '6L\u{1f600}' : ((var39).message)) : true
            };
            break;
          }
          case 972563115: {
            {
              int loc1 = 28;
              while (--loc1 > 0){
                var168 ??= ((((Duration() > var45) ? (!(((var35).flagY))) : true) ? (!(var41)) : true) ? MapEntry<double, double>(0.6293600783887213, 0.09057154149314794) : var168);
              }
            }
            break;
          }
        }
        if ((bool.hasEnvironment((((var41 ? ((var109[var21[6442450943]!]! ? var109[(((true ? 0.5177365087351948 : var135[var151[var83]!]!)).compareTo(var43) as int)]! : var41) ? (13 < var79) : var41) : true)).toString())))) {
          if (false) {
            try {
              {
                Uint8List? loc1 = (Uint8List.fromList((List<int>.filled(19, ((true ? var41 : var149['m0\u{1f600}Tlr\u{1f600}']!) ? 28 : var137[var25[-41]!]!)))));
                throw Float64x2List(39);
              }
              var152 = <String,double>{
                (Uri.decodeQueryComponent('WCR')) : var43,
                (var41 ? var155[(var84 ?? var115[-20]!)]! : var115[27]!) : ((double.maxFinite as double) + (-(-30))),
                var147[(~(((var43).truncate() as int)))]! : 0.15523575807683598,
                (((RegExp('PJ')).isCaseSensitive) ? var155[(var133[var25[var21[(-(((var133[(var41 ? var43 : 0.8591699227011366)]! ? -2147483647 : 14) << var75)))]!]!]! ? '' : (var41 ? var83 : 'j'))]! : ((FormatException('rn\u2665\u{1f600}x ', 22, 13)).message)) : (tan((-((var41 ? 0.08199359930284988 : (0.3649527392765193 +                 (var3).foo1_Extension0(loc0, null, <int,int>{
                  var75 : var75
                })))))) as double)
              };
            } on OutOfMemoryError {
              oom();
            } on StackOverflowError {
              oom();
            } catch (exception, stackTrace) {
              /// Single-line documentation comment.
              var166 ??= MapEntry<double, bool>(0.038747447443407634, true);
            }
            if (((<bool>[false] + <bool>[var125[(('f3cnfCS').endsWith((((var41 ? Deprecated('8C5') : var39)).message)))]!, (true ? ((var87).movePrevious()) : var133[(-(0.3270577982114702))]!), true]) == (true ? Exception(25) : var185))) {
              if ((var141[(~((Float32x4.zwyx as int)))]! || (var133[var43]! && (true ? false : false)))) {
                var121 = WeakReference<int>(31);
              }
            } else {
((Uint8List.fromList(Uint32List.fromList(new Int8List(19)))).fillRange(-12, (true ? (Float32x4.zyyw as int) : (var75--)), -76));
              var78 = null;
            }
          } else {
            if (((!(((RuneIterator('mB+')).moveNext()))) ? true : ((!(var149[var99[9007199254740991]!]!)) ? ((-((-(-11)))) > var79) : ((RuneIterator('M7O')).movePrevious())))) {
              var53 = RangeError.range(47, 47, 3, 'lQ\u{1f600}@8W', '\u{1f600}');
            }
            var155.forEach((loc1, loc2){
              var93 = <bool>[true, true, true];
            });
          }
          if (var41) {
            var139.forEach((loc1, loc2){
              {
                int loc3 = 0;
                do {
                  var126 = <bool,bool>{
                    true : true,
                    false : true,
                    false : true,
                    true : false
                  };
                  var9 = Uint8ClampedList(46);
                } while (++loc3 < 6);
              }

              var40 = Deprecated(')m\u2665dSA');
            });
          }
        }
      }
    }
    if (((var35).flagX)) {
      {
        MapEntry<bool, int> loc0 = MapEntry<bool, int>(false, 1);
        var175 = MapEntry<int, double>(49, 0.704281798467388);
        throw IntegerDivisionByZeroException();
      }
    } else {
      /*
       * Multi-line
       * comment.
       */
      {
        UnimplementedError? loc0 = UnimplementedError('GBV');
        var102 = var102;
((var147).clear());
      }
    }    return var86;
  }

  @pragma("vm:entry-point")
@pragma('')
  Endian foo1_Extension1(Map<double, bool>? par1, MapEntry<String, int> par2, int par3){
    if (par3 >= 13) {
      return (((false ? var41 : var41) ? false : ((!(true)) ? (bool.parse((var41 ? 'QgG' : 'yvLpQ'))) : var41)) ? (Endian.little) : (Endian.host));
    }    return ((!((bool.fromEnvironment('k1')))) ? (Endian.host) : (Endian.big));
  }

  Map<int, int> foo1_Extension2(Int64List? par1, int par2){
    if (par2 >= 11) {
      return (false ? <int,int>{
        (par2 << var75) : (par2--),
        var7[2147483647]! : 22,
        var75 : (Uint32List.bytesPerElement as int),
        var9[var9[var21[var15[43]!]!]!]! : var145[(Int32x4.wwxy as int)]!,
        (true ? var75 : (-(var15[-61]!))) : par2
      } : <int,int>{
        (Float32x4.xwyy as int) : (par2++),
        ((-30 ?? (~((var109[-67]! ? (-71 ^ par2) : 41)))) ?? -20) : (Int32x4.yyxx as int),
        var75 : 4294967295,
        -97 : par2
      });
    }    if (((((false ? var83 : var83)).isEmpty) ? true : true)) {
      for (int loc0 = 0;loc0 < 11;loc0++){
        {
          int loc1 = 0;
          do {
            {
              int loc2 = 0;
              do {
                var69 = var71;
((var17).add(var7[-16]!));
              } while (++loc2 < 10);
            }

            var31 = Float64x2List(45);
          } while (++loc1 < 7);
        }

      }
      var147 = (Map<int, String>.identity());
    }    return <int,int>{
      (false ? var13[(var41 ? var75 : -1)]! : var21[-48]!) : (~(16)),
      ((var99 == Uint16List.fromList(Int32List(28))) ? var75 : var137[0.047151155388707844]!) : (--var75),
      (++var75) : (-(var145[var75]!))
    };
  }


}

main() {
  try {
    foo0(var69, var90, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1(var170);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    foo2(StateError('\u{1f600}'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo2() throws');
  }
  try {
    foo3(var109);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo3() throws');
  }
  try {
    (var125).foo0_Extension0(var111, RuneIterator.at('8tB3l', 30), IndexError.withLength(17, 11), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var125).foo0_Extension0() throws');
  }
  try {
    (var3).foo1_Extension0((((RegExp('')).isDotAll) ? (~(var11[var19[var7[var75]!]!]!)) : (true ? var5[3]! : ((Duration() >= Duration()) ? (Float32x4.wyxz as int) : -59))), null, <int,int>{
      -88 : 15,
      45 : 2147483647
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var3).foo1_Extension0() throws');
  }
  try {
    (var3).foo1_Extension1(((((var83).endsWith('-Z')) ? var41 : true) ? ((Uint8List(16)).sublist((Float32x4.xyzx as int), -36)) : Uint64List.fromList(<int>[17, -7])), MapEntry<double, int>(0.3495629299660209, 7), new MapEntry<int, double>(39, 0.46340642260731024), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var3).foo1_Extension1() throws');
  }
  try {
    (var71).foo2_Extension0(var22);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var71).foo2_Extension0() throws');
  }
  try {
    var71.foo2_Extension1(var29, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var71.foo2_Extension1() throws');
  }
  try {
    fooE3(var3).foo3_Extension0(var57, Duration(), MapEntry<String, bool>('Az\u{1f600}&b', true));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE3(var3).foo3_Extension0() throws');
  }
  try {
    var3.foo3_Extension1(((bool.parse(var147[var21[1]!]!)) ? var67 : ConcurrentModificationError(9)), Uint16List.fromList(Uint8ClampedList.fromList(Uint8ClampedList.fromList(Uint32List(9)))), (false ? Uint16List(39) : var14));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var3.foo3_Extension1() throws');
  }
  try {
    fooE3(var3).foo3_Extension2((((var147).isNotEmpty) ? (var41 ? Runes('X\u2665ny\u2665R') : Runes('')) : Runes('-hYzPCV')), MapEntry<String, bool>('&bdP+&', false));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE3(var3).foo3_Extension2() throws');
  }
  try {
    var175.foo4_Extension0(var90, new Expando<String>('ZUr'), Runes('\u{1f600}\u{1f600}O'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var175.foo4_Extension0() throws');
  }
  try {
    (var175).foo4_Extension1(StateError(''), (atan(((((!(var41)) ? var41 : false) ? 0.7322164297854298 : var44) ?? var43)) as double), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var175).foo4_Extension1() throws');
  }

  try {
    X0().foo0_0(RangeError.value(48, 'R)\u{1f600}N\u{1f600}hq', 'q'), MapEntry<String, bool>('nQ@5lm', true), ((var45 >= Duration()) ? Int32x4List(11) : var29));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0().foo0_1(MapEntry<String, double>(')Hs', 0.39614011580247144), var86, Expando<bool>('AsHB\u2665q'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_1 throws');
  }
  try {
    X0().foo0_2(var121, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_2 throws');
  }
  try {
    X0()(Float64x2List(8), MapEntry<double, bool>(0.24902400782430634, false), var75, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    (X0()).foo0_Extension0(Float64x2.fromFloat32x4(Float32x4.fromFloat64x2(Float64x2.zero())), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X0()).foo0_Extension0 throws');
  }
  try {
    X0().foo0_Extension1(new UnimplementedError('S\u2665zfP2'), <int,int>{
      14 : 39,
      48 : 6442450943,
      -1 : -21,
      -89 : -76,
      -4294967296 : 34
    }, ((-57 < var43) ? var4 : ByteData(34)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension1 throws');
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
    X1().foo1_1(var21, var19, ((true ? var141[var15[26]!]! : var41) ? Expando<bool>('') : Expando<bool>('\u{1f600}GB#')));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_1 throws');
  }
  try {
    X1()(var32, var165, (Int32x4.wwxx as int), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    XE1(X1()).foo1_Extension0(IntegerDivisionByZeroException(), var63, ((var9 ?? ((var139[0.11740801749325047]!).codeUnits)) ?? Uint64List.fromList(Int64List(27))));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE1(X1()).foo1_Extension0 throws');
  }
  try {
    X1().foo1_Extension1(<double,bool>{
      0.022943198716730007 : true,
      0.3353484491820159 : false,
      0.8754812865599542 : true,
      0.6973492976690774 : false
    }, var185, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension1 throws');
  }
  try {
    XE1(X1()).foo1_Extension2(var20, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE1(X1()).foo1_Extension2 throws');
  }
  try {
    X0().foo0_0(IndexError.withLength(34, 12), MapEntry<String, bool>('ZZwPhK0', false), new Int32x4List(43));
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

}