// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 173 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Set<String>? var0 = <String>{'2Amqe\u{1f600}'};
Endian var1 = (Endian.little);
Endian? var2 = (Endian.big);
ByteData var3 = ByteData(10);
ByteData? var4 = ByteData(23);
Int8List var5 = Int8List.fromList(Int8List(43));
Int8List? var6 = Int8List.fromList(Int64List(1));
Uint8List var7 = Uint8List.fromList(<int>[-10, 2, 21]);
Uint8List? var8 = Uint8List(13);
Uint8ClampedList var9 = new Uint8ClampedList(12);
Uint8ClampedList? var10 = Uint8ClampedList.fromList(Int16List(9));
Int16List var11 = Int16List(46);
Int16List? var12 = Int16List.fromList(Uint32List.fromList(Uint8List(9)));
Uint16List var13 = Uint16List.fromList(Uint16List(0));
Uint16List? var14 = Uint16List.fromList(new Uint16List(31));
Int32List var15 = Int32List(23);
Int32List? var16 = Int32List.fromList(Int8List(33));
Uint32List var17 = Uint32List.fromList(Int32List(9));
Uint32List? var18 = Uint32List.fromList(Int64List(41));
Int64List var19 = Int64List(34);
Int64List? var20 = Int64List.fromList(Uint32List.fromList(Uint64List.fromList(Int8List(37))));
Uint64List var21 = Uint64List.fromList(Uint64List(31));
Uint64List? var22 = Uint64List.fromList(<int>[if (false)7]);
Float32List var23 = Float32List.fromList(Float64List.fromList(Float64List(8)));
Float32List? var24 = Float32List.fromList(<double>[0.114651951144498, 0.889022948422392, 0.29361396433205633]);
Float64List var25 = Float64List.fromList(Float32List.fromList(<double>[0.4054735782154635]));
Float64List? var26 = Float64List(1);
Float32x4List var27 = Float32x4List(1);
Float32x4List? var28 = Float32x4List(6);
Int32x4List var29 = Int32x4List(0);
Int32x4List? var30 = new Int32x4List(43);
Float64x2List var31 = Float64x2List(19);
Float64x2List? var32 = Float64x2List(7);
Float32x4 var33 = Float32x4.zero();
Float32x4? var34 = Float32x4.splat(0.9348025102055442);
Int32x4 var35 = Int32x4(15, 22, 47, 9);
Int32x4? var36 = Int32x4.bool(true, false, true, false);
Float64x2 var37 = Float64x2(0.1645864338343851, 0.5038100258600535);
Float64x2? var38 = Float64x2(0.5437299785683152, 0.398496169241249);
Deprecated var39 = new Deprecated('11');
Deprecated? var40 = Deprecated('X\u{1f600}O');
bool var41 = true;
bool? var42 = true;
double var43 = 0.018757069078229494;
double? var44 = 0.9172161914616465;
Duration var45 = Duration();
Duration? var46 = Duration();
Error var47 = Error();
Error? var48 = Error();
AssertionError var49 = AssertionError(27);
AssertionError? var50 = AssertionError(18);
TypeError var51 = TypeError();
TypeError? var52 = TypeError();
ArgumentError var53 = ArgumentError.notNull('Xx)y\u{1f600}bi');
ArgumentError? var54 = ArgumentError.notNull('mU');
RangeError var55 = RangeError.index(43, 35, '8meBHK\u{1f600}', 'juFTY', 38);
RangeError? var56 = RangeError(2);
IndexError var57 = IndexError.withLength(0, 25);
IndexError? var58 = IndexError(37, 24, '3\u2665V', 'FA', 0);
UnsupportedError var59 = UnsupportedError('63rMYT\u2665');
UnsupportedError? var60 = UnsupportedError('jdfe');
UnimplementedError var61 = UnimplementedError('\u{1f600}');
UnimplementedError? var62 = UnimplementedError('46lj');
StateError var63 = new StateError('zbS');
StateError? var64 = StateError('');
ConcurrentModificationError var65 = ConcurrentModificationError(18);
ConcurrentModificationError? var66 = ConcurrentModificationError(38);
StackOverflowError var67 = StackOverflowError();
StackOverflowError? var68 = StackOverflowError();
Exception var69 = Exception(21);
Exception? var70 = Exception(24);
FormatException var71 = FormatException('W6&K0C', 16, 24);
FormatException? var72 = FormatException('M', 41, 3);
IntegerDivisionByZeroException var73 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var74 = IntegerDivisionByZeroException();
int var75 = -37;
int? var76 = -7;
Null var77 = null;
Null? var78 = null;
num var79 = 0.14913774565633764;
num? var80 = 0.723495695316432;
RegExp var81 = RegExp('-KY@YCq');
RegExp? var82 = RegExp('Zfyvy');
String var83 = '';
String? var84 = '0@w2t2p';
Runes var85 = Runes('rcl');
Runes? var86 = Runes('QCpsc');
RuneIterator var87 = RuneIterator.at('lKJ\u{1f600}!', 10);
RuneIterator? var88 = RuneIterator.at('g', 7);
StringBuffer var89 = StringBuffer(34);
StringBuffer? var90 = StringBuffer(10);
Symbol var91 = Symbol('Q');
Symbol? var92 = Symbol('bDcf00');
List<bool> var93 = <bool>[false, false, true, true, false];
List<bool>? var94 = <bool>[false, true, false, false, false];
List<double> var95 = <double>[0.4713114968607679];
List<double>? var96 = <double>[0.7478954271140559, 0.7331930789715518, 0.5345667140295075];
List<int> var97 = Int32List.fromList(Uint32List.fromList(Uint8ClampedList.fromList(Uint32List(11))));
List<int>? var98 = Uint32List.fromList(<int>[-47, -99, 4294967295, 23]);
List<String> var99 = <String>['k-rciv', 'kWZ\u{1f600}m', '', 'pwIC-c', 'd&T7oRI'];
List<String>? var100 = null;
Set<bool> var101 = <bool>{true, false, true, true, true};
Set<bool>? var102 = <bool>{true, false};
Set<double> var103 = <double>{0.5022700666944827};
Set<double>? var104 = <double>{0.22662494620705254, 0.7444718411143852, 0.2555582404161696, 0.6110802613561828, 0.3583560291806507};
Set<int> var105 = <int>{...<int>{28, -66}, -90, -62, if (false)18
else -69, for (int loc0 in <int>[-14, 11, 21, -31, -26])
-69, 34};
Set<int>? var106 = <int>{24, for (int loc0 in <int>{8589934591, 9007199254740992, -36, 9, -55})
32, -10, -51, -68};
Set<String> var107 = <String>{'\u26650'};
Set<String>? var108 = <String>{'', 'Zg)o\u{1f600}a', 'i08\u26655-F', 'DN', '', ''};
Expando<bool> var109 = Expando<bool>('j0k');
Expando<bool>? var110 = Expando<bool>('uNJB');
Expando<double> var111 = Expando<double>('!4IXu');
Expando<double>? var112 = Expando<double>('i7XPn');
Expando<int> var113 = Expando<int>('w\u{1f600}t\u{1f600}fO');
Expando<int>? var114 = new Expando<int>('');
Expando<String> var115 = Expando<String>('N)2g\u2665');
Expando<String>? var116 = Expando<String>('mX');
WeakReference<bool> var117 = WeakReference<bool>(true);
WeakReference<bool>? var118 = WeakReference<bool>(true);
WeakReference<double> var119 = WeakReference<double>(0.8163160626138878);
WeakReference<double>? var120 = new WeakReference<double>(0.171299601933956);
WeakReference<int> var121 = WeakReference<int>(42);
WeakReference<int>? var122 = WeakReference<int>(7);
WeakReference<String> var123 = WeakReference<String>('\u{1f600}i1\u2665eZ');
WeakReference<String>? var124 = WeakReference<String>('SOR');
Map<bool, bool> var125 = <bool,bool>{
  true : true,
  false : false
};
Map<bool, bool>? var126 = <bool,bool>{
  true : true,
  false : true,
  true : false,
  true : false,
  false : false,
  false : false
};
Map<bool, double> var127 = <bool,double>{
  true : 0.24376788715402398
};
Map<bool, double>? var128 = <bool,double>{
  true : 0.19662118717745036,
  true : 0.04592012979539539,
  true : 0.2886575330571739
};
Map<bool, int> var129 = <bool,int>{
  true : 22,
  false : -10,
  false : 1,
  false : 4294967297
};
Map<bool, int>? var130 = <bool,int>{
  false : 16,
  true : -61,
  true : 8,
  false : 26,
  false : 41
};
Map<bool, String> var131 = <bool,String>{
  true : 'Os',
  true : 'w'
};
Map<bool, String>? var132 = <bool,String>{
  true : 'XYxRG5',
  true : '',
  true : 'sO36'
};
Map<double, bool> var133 = <double,bool>{
  0.06306086599936911 : true,
  0.5322818678236741 : false,
  0.3924812625638129 : true,
  0.9586380956245918 : true
};
Map<double, bool>? var134 = <double,bool>{
  0.4239658758185805 : true,
  0.21568803000331394 : true,
  0.2709000523897077 : false,
  0.8824908799165233 : false,
  0.8966313591202759 : false,
  0.15869308136588045 : false
};
Map<double, double> var135 = <double,double>{
  0.010364450389528268 : 0.3179333505577664,
  0.24532579337081262 : 0.5903018519949892
};
Map<double, double>? var136 = <double,double>{
  0.980645363916217 : 0.4537038214284005,
  0.42310237128506833 : 0.05352869220483025,
  0.43609103467444077 : 0.6481456427608259,
  0.6669159655902663 : 0.8083012843048621
};
Map<double, int> var137 = <double,int>{
  0.20304896165780206 : -50
};
Map<double, int>? var138 = <double,int>{
  0.9636164610215833 : -75,
  0.18080516078131192 : 5,
  0.6158971466751859 : 9007199254740991,
  0.14691880760854903 : -9,
  0.1252574299221917 : -58
};
Map<double, String> var139 = <double,String>{
  0.1691036726626104 : 'DmU4',
  0.5292798172561987 : '',
  0.7317837167109456 : '1I',
  0.2591185227548657 : 'vN',
  0.20489554252727216 : 'fuc@@!\u2665'
};
Map<double, String>? var140 = <double,String>{
  0.19076205971013027 : 'coJ',
  0.015990111308963773 : 'A22C\u{1f600}'
};
Map<int, bool> var141 = <int,bool>{
  -45 : false,
  45 : false,
  22 : false,
  18 : true,
  -60 : true,
  11 : false
};
Map<int, bool>? var142 = <int,bool>{
  7 : false
};
Map<int, double> var143 = <int,double>{
  -32 : 0.40405960630542515,
  3 : 0.19756208004197517,
  -37 : 0.5566505903725639
};
Map<int, double>? var144 = <int,double>{
  -56 : 0.9553692236342758,
  -25 : 0.8980778450274852,
  -0 : 0.7447436817963661,
  -30 : 0.04438442445323354,
  -65 : 0.4282320227192241,
  -3 : 0.9647286713870858
};
Map<int, int> var145 = <int,int>{
  40 : 3,
  27 : -9,
  48 : 40
};
Map<int, int>? var146 = <int,int>{
  -65 : -55,
  30 : 1,
  32 : -68
};
Map<int, String> var147 = <int,String>{
  40 : '3UfMF\u{1f600}N',
  -84 : '9Db',
  -86 : '3\u{1f600}Wz\u{1f600}N',
  -80 : 'TOt',
  ...<int,String>{
    -4294967296 : '',
    -82 : 'mLj(',
    2 : 'YViF\u2665',
    2 : ' A \u{1f600})'
  }
};
Map<int, String>? var148 = <int,String>{
  if (false)  28 : 'N\u2665'
  else   35 : '!C\u2665oTb',
  for (int loc0 in <int>[21, -40, 10, -9007199254740992, 11])
  9007199254740991 : 'X'
};
Map<String, bool> var149 = <String,bool>{
  'YUv' : true
};
Map<String, bool>? var150 = <String,bool>{
  '' : false,
  'fhL\u2665mo7' : false,
  'F\u{1f600}oL' : true
};
Map<String, double> var151 = <String,double>{
  'A-za\u{1f600}' : 0.10476741057472672
};
Map<String, double>? var152 = <String,double>{
  '2Y' : 0.6373234092511302
};
Map<String, int> var153 = <String,int>{
  'b8Kiv\u2665' : 6442450944,
  ')' : 26
};
Map<String, int>? var154 = <String,int>{
  'G!GE' : -84,
  '\u266559v&T' : -32,
  'qZ4' : 2147483648,
  'besboUS' : 0
};
Map<String, String> var155 = <String,String>{
  'B\u{1f600}bs' : '\u2665\u{1f600}',
  'B!' : ''
};
Map<String, String>? var156 = <String,String>{
  'B9Ip' : 'C\u{1f600}m',
  '\u{1f600}k#VLA' : '',
  ')dTh' : 'h2\u{1f600}jo',
  'v' : ' (AD'
};
MapEntry<bool, bool> var157 = MapEntry<bool, bool>(true, false);
MapEntry<bool, bool>? var158 = MapEntry<bool, bool>(true, true);
MapEntry<bool, double> var159 = MapEntry<bool, double>(false, 0.68381018398674);
MapEntry<bool, double>? var160 = MapEntry<bool, double>(true, 0.6109990395361965);
MapEntry<bool, int> var161 = MapEntry<bool, int>(true, 40);
MapEntry<bool, int>? var162 = MapEntry<bool, int>(true, 5);
MapEntry<bool, String> var163 = MapEntry<bool, String>(true, 'YWuwOe');
MapEntry<bool, String>? var164 = MapEntry<bool, String>(false, 'm+pju!&');
MapEntry<double, bool> var165 = MapEntry<double, bool>(0.7803583576350663, true);
MapEntry<double, bool>? var166 = MapEntry<double, bool>(0.8512763926517346, true);
MapEntry<double, double> var167 = MapEntry<double, double>(0.5142195470711152, 0.8692073968408497);
MapEntry<double, double>? var168 = MapEntry<double, double>(0.9283878387356196, 0.8902086527522967);
MapEntry<double, int> var169 = new MapEntry<double, int>(0.386757746057631, 43);
MapEntry<double, int>? var170 = MapEntry<double, int>(0.4254254255766301, 10);
MapEntry<double, String> var171 = MapEntry<double, String>(0.8267454906808657, '9Sh');
MapEntry<double, String>? var172 = MapEntry<double, String>(0.7014794271327542, 'X');
MapEntry<int, bool> var173 = MapEntry<int, bool>(27, true);
MapEntry<int, bool>? var174 = MapEntry<int, bool>(49, false);
MapEntry<int, double> var175 = MapEntry<int, double>(27, 0.20914272289910918);
MapEntry<int, double>? var176 = MapEntry<int, double>(21, 0.4923428849654553);
MapEntry<int, int> var177 = MapEntry<int, int>(23, 4);
MapEntry<int, int>? var178 = MapEntry<int, int>(23, 38);
MapEntry<int, String> var179 = new MapEntry<int, String>(8, 'fH6');
MapEntry<int, String>? var180 = MapEntry<int, String>(24, 'JMvA8K4');
MapEntry<String, bool> var181 = MapEntry<String, bool>('#HsZ', false);
MapEntry<String, bool>? var182 = MapEntry<String, bool>('', false);
MapEntry<String, double> var183 = MapEntry<String, double>('Ke\u{1f600}cR', 0.4007889937926624);
MapEntry<String, double>? var184 = MapEntry<String, double>('I5', 0.5834605523480719);
MapEntry<String, int> var185 = MapEntry<String, int>('V6f', 25);
MapEntry<String, int>? var186 = MapEntry<String, int>('C\u2665Bj@\u{1f600}', 22);
MapEntry<String, String> var187 = MapEntry<String, String>('Hc\u{1f600}tD', 'wDo\u{1f600}S');
MapEntry<String, String>? var188 = MapEntry<String, String>('gjGF', '');

Deprecated? foo0(Map<bool, double> par1, int par2){
  if (par2 >= 0) {
    return (deprecated);
  }  {
    Set<String>? loc0 = <String>{var83};
    {
      WeakReference<String> loc1 = WeakReference<String>('BdU8\u2665\u2665');
      var17 = (true ? ((Uint32List(28)).sublist(var13[(Float32x4.wxww as int)]!, (var41 ? var76 : var76))) : var17);
    }
  }
  switch (var75){
    case 1147533534: {
      print(<String>{('u' * 37)});
      break;
    }
    case 1147533538: {
      switch ((var75++)){
        case 3143175493: {
          {
            MapEntry<String, bool> loc0 = var181;
            for (int loc1 = 0;loc1 < 7;loc1++){
              /*
               * Multi-line
               * comment.
               */
              var112 = Expando<double>('');
            }
          }
          break;
        }
        case 3143175495: {
          var93 = var93;
          break;
        }
        default: {
          var166 = MapEntry<double, bool>(0.8695185438612983, true);
          break;
        }
      }
      break;
    }
    default: {
      /// Single-line documentation comment.
      {
        Uint8ClampedList? loc0 = (true ? Uint8ClampedList(26) : var10);
        /**
         ** Multi-line
         ** documentation comment.
         */
        var76 ??= -41;
        if (var133[(var44 ?? (((var81).isDotAll) ? (32 / (true ? 0.9135403824565013 : var43)) : var135[0.4610143654783081]!))]!) {
          for (int loc1 = 0;loc1 < 31;loc1++){
            /// Single-line documentation comment.
            throw (Int64List.fromList(((Int32List.fromList(Uint32List.fromList(Uint32List.fromList(Uint8List(9))))).sublist((var145[((20 & ((Float32x4.wyzy as int) << (-((var75--))))) >>> -72)]! >>> var129[false]!), 41))));
          }
          for (int loc1 in Int32List.fromList(Uint8List.fromList(Int8List.fromList(Int16List(14))))){
            var2 ??= (Endian.little);
            var128 = var128;
          }
        }
      }
      break;
    }
  }  return Deprecated('cT!U');
}

Map<double, double> foo1(List<String>? par1){
  /*
   * Multi-line
   * comment.
   */
  var104 = ((((-(0.8200539560996332))).isInfinite) ? var103 : <double>{(-(0.20493711465913678)), (false ? var23[((!(true)) ? 45 : (Int32x4.ywwx as int))]! : var135[(-(var111[-46]!))]!)});
  {
    int loc0 = 0;
    while (--loc0 > 0){
      for (int loc1 in ((Int64List(23)).sublist(((var75--) | (var41 ? (46 >> (var75 >> var9[var75]!)) : (++var75))), var76))){
        throw Float64List(14);
      }
    }
  }  return var135;
}

@pragma('')
Int8List? foo2(List<String> par1, Map<bool, bool> par2, Set<double>? par3){
((StringBuffer(31)).writeCharCode(var145[((var41 ? var15[-72]! : -1) >>> ((var75++) >>> var19[-18]!))]!));
  var128 = <bool,double>{
    ((var81).isUnicode) : 0.621957600410687,
    ((Int32x4.bool(false, true, false, true)).flagW) : ((var41 ? var44 : var44) ?? var43),
    var41 : (log10e as double)
  };  return Int8List.fromList(Uint16List(9));
}

extension fooE0 on Float64x2 {
@pragma('6Kd1')
  List<bool> foo0_Extension0(int par1){
    if (par1 >= 37) {
      return var93;
    }    for (int loc0 in (var9 + var11)){
      var93 = (((bool.hasEnvironment('Hz3Tt')) ? <bool>[((var147).isEmpty), (var43 < 0.8666049704785144), var41] : <bool>[false, var41, false, var41]) ?? <bool>[(var109[var11[-30]!]! ? var149[var83]! : ((<int,String>{
        ((((RuneIterator.at('\u{1f600}rT', 19)).movePrevious()) ?? var141[var75]!) ? (-43 ^ var75) : var13[var75]!) : var155[var115[loc0]!]!,
        17 : var147[(loc0++)]!
      }).isNotEmpty)), var41, true, var109[(true ? 24 : (Duration.secondsPerMinute as int))]!]);
      for (int loc1 in Uint64List.fromList(new Int32List(33))){
        var152 = <String,double>{
          var83 : 0.8090422682853008
        };
        switch ((var41 ? var113[(loc0++)]! : ((((Float32x4.zero()).z as double)).truncate() as int))){
          case 2701741309: {
            /*
             * Multi-line
             * comment.
             */
((<int,String>{
              var5[var21[var13[var137[0.2202592422595554]!]!]!]! : ('FV3C' + (true ? var83 : (false ? var83 : var83)))
            }).addAll((Map<int, String>.of(<int,String>{
              (Float32x4.wwzy as int) : 'gZ',
              (loc0--) : '0lPn\u{1f600}xo'
            }))));
            break;
          }
          case 2701741313: {
            switch ((((RegExp('zNv#5#')).hasMatch(var131[var93[(loc0++)]!]!)) ? (-16 ^ (Float32x4.xxzy as int)) : var9[(Float32x4.yywz as int)]!)){
              case 1599531824: {
                for (int loc2 = 0;loc2 < 41;loc2++){
                  var112 ??= Expando<double>('uDNs)(E');
                  var30 = var29;
                }
                break;
              }
              case 1599531825: {
                var176 = MapEntry<int, double>(18, 0.2864408840128727);
                break;
              }
              case 1599531826: {
                var50 ??= AssertionError(16);
                break;
              }
            }
            break;
          }
          default: {
            for (int loc2 = 0;loc2 < 28;loc2++){
              var149 = <String,bool>{
                (var41 ? '' : ((-73 < var79) ? var83 : (true ? '' : var99[loc0]!))) : (!(((Duration() <= var45) ? false : ((RuneIterator.at('!Wh-', 40)).movePrevious()))))
              };
            }
            break;
          }
        }
      }
    }    return <bool>[var109[-22]!];
  }

  @pragma("vm:prefer-inline")
  Int32List? foo0_Extension1(int par1){
    if (par1 >= 23) {
      return var16;
    }    /// Single-line documentation comment.
    for (bool loc0 in     fooE0(var37).foo0_Extension0(0)){
      if (var41) {
        var136 = var135;
        {
          int loc1 = 0;
          do {
            var126 = <bool,bool>{
              (!(true)) : true,
              false : (!(var41)),
              true : ((var79 ?? 28) >= 0.7845901638340784),
              ((RuneIterator('3(N')).moveNext()) : ((!(((var43).isNaN))) ? (loc0 ? true : (!(var109[(var43 ~/ loc1)]!))) : ((false || true) && (bool.fromEnvironment('y('))))
            };
          } while (++loc1 < 16);
        }

      }
      {
        int loc1 = 0;
        do {
          var160 ??= MapEntry<bool, double>(false, 0.7816358064087969);
          return (Int32List.fromList(((var133[0.383557088297105]! ? var17 : Int64List.fromList(Uint32List.fromList(Uint8List.fromList(Int16List.fromList(Int8List.fromList(Int8List.fromList(<int>[var75]))))))) ?? var9)));
        } while (++loc1 < 10);
      }

    }
((Uint32List(31)).insert((~(42)), var11[(var75++)]!));    return var16;
  }


}

extension fooE1 on Map<int, String> {
  @pragma("vm:always-consider-inlining")
  @pragma("vm:entry-point")
  MapEntry<String, String>? foo1_Extension0(TypeError? par1, StateError? par2, int par3){
    if (par3 >= 15) {
      return MapEntry<String, String>('z', 'YK');
    }((((!(true)) ? ((((true ? RegExp('Be\u26655cMs') : RegExp('W1E'))).isCaseSensitive) ? var13 : (var13 ?? var11)) : (var7 ?? var7))).clear());
    return MapEntry<String, String>('RY', 'mo @gSy');
  }

  @pragma("vm:always-consider-inlining")
  @pragma("vm:never-inline")
  WeakReference<String>? foo1_Extension1(){
    switch ((-((-(((-((true ? 13 : (-(6))))) & var145[(var41 ? var11[var7[12]!]! : 49)]!)))))){
      case 916108571: {
        switch ((~(var21[(++var75)]!))){
          case 2155585233: {
            var78 ??= null;
            break;
          }
          case 2155585238: {
            return WeakReference<String>('I0mj');
            break;
          }
          default: {
            if (((((RegExp('WN')).isMultiLine) || (!((false ? var133[(-(var43))]! : var41)))) ? var41 : (<String>[var83, var131[var41]!, var131[var133[(var79 / -77)]!]!] == new Float32x4List(27)))) {
              var32 = Float64x2List(30);
              for (Float64x2 loc0 in ((Float64x2List(1)).sublist((-((Float32x4.wyxx as int))), 9007199254740992))){
                var184 ??= ((true ? false : (!(false))) ? ((((var43 - ((false ? var75 : var75) + (-(var43))))).isInfinite) ? MapEntry<String, double>('E\u{1f600}gaX', 0.003392046891670164) : MapEntry<String, double>('', 0.9475464750826635)) : ((true ? var41 : (false ^ true)) ? var184 : new MapEntry<String, double>('rL', 0.4647076171175165)));
                {
                  int loc1 = 0;
                  do {
                    var30 = Int32x4List(19);
                    var76 ??= (20 ~/ (-(0.19773896792246515)));
                  } while (++loc1 < 48);
                }

              }
            } else {
              var22 = Uint64List(37);
((Uint64List.fromList(Uint32List.fromList(Uint8ClampedList(30)))).insert(-86, (var41 ? var75 : (--var75))));
            }
            break;
          }
        }
        break;
      }
      case 916108580: {
((Uint8List.fromList(Int8List.fromList(Int32List.fromList(Int32List(45))))).fillRange((var75--), (-16 << var13[var21[14]!]!), -27));
        break;
      }
      default: {
        var155.forEach((loc0, loc1){
          var127.forEach((loc2, loc3){
            throw <bool,double>{
              true : 0.48627849069730744,
              true : 0.3426966281702182
            };
          });
        });
        break;
      }
    }
    if ((!(((new RegExp('\u2665lGMFfY')).hasMatch(((null).toString())))))) {
      {
        int loc0 = 0;
        do {
          {
            int loc1 = 0;
            do {
              if (true) {
                var14 = Uint16List.fromList(Int32List(4));
              }
            } while (++loc1 < 34);
          }

          print(Float32x4List(35));
        } while (++loc0 < 41);
      }

      if (true) {
        if (var109[-2147483648]!) {
          var133.forEach((loc0, loc1){
            var14 = var13;
          });
        } else {
          {
            int loc0 = 26;
            while (--loc0 > 0){
              var169 = MapEntry<double, int>(0.7528538104092787, 32);
              var145.forEach((loc1, loc2){
((<int>{27}).clear());
              });
            }
          }
        }
        var51 = TypeError();
      } else {
        var153 = <String,int>{
          var83 : (-36 << (var75--)),
          var115[27]! : (Int32x4.zxxz as int),
          (((Deprecated('4sdwXv')).toString()) + var83) : (Int32x4.wxxx as int),
          'g\u{1f600}D' : (++var75)
        };
      }
    } else {
      var87 = RuneIterator('rs)');
    }    return WeakReference<String>('LH\u2665x');
  }

  @pragma("vm:never-inline")
  WeakReference<int> foo1_Extension2(Deprecated? par1, int par2){
    if (par2 >= 8) {
      return var121;
    }    var115 = Expando<String>('F\u{1f600}E\u{1f600}');
    for (int loc0 = 0;loc0 < 43;loc0++){
((new Uint64List(45)).fillRange(-71, (false ? var15[41]! : 38), var76));
    }    return ((bool.hasEnvironment('')) ? var121 : WeakReference<int>(30));
  }


}

extension fooE2 on MapEntry<bool, double> {
@pragma('b&7eD\u{1f600})')
  Float64List? foo2_Extension0(Map<String, double>? par1, Map<int, bool>? par2, Set<String> par3, int par4){
    if (par4 >= 8) {
      return Float64List.fromList(<double>[var43, 0.4550305188259398, (var79 / (-(par4)))]);
    }    return var26;
  }

  Map<double, int> foo2_Extension1(Map<bool, double> par1, Int16List par2, int par3){
    if (par3 >= 15) {
      return <double,int>{
        (false ? ((true ? (-(6)) : (var41 ? 0.9409541620095734 : -77)) / (-(((var41 || (!((<String>[var83] == var39)))) ? 0.31634797606852294 : (true ? var79 : 0.07247285100417389))))) : var43) : 26,
        var25[(par3++)]! : 45,
        par1[(!(false))]! : ((Float32x4.wxyw as int) ?? ((var75--) ^ -2)),
        0.20943861650488116 : ((((var43).isFinite) & var41) ? -68 : (Int32x4.yxwx as int)),
        var135[(-((0.3872814546270621 - par3)))]! : (~(((var141[par3]! ? (true ? var76 : var76) : 8) ?? -84)))
      };
    }    // Single-line comment.
    var141 = <int,bool>{
      (~((var75++))) : true,
      var75 : true,
      ((var41 ? (((var41 ? true : false) | (var109[-20]! ? <int,bool>{
        ((!((true ? (var79 < 0.41353384118243564) : false))) ? (-(6442450944)) : var153['88']!) : (!(var93[(var75++)]!)),
        (-((true ? ((true ? var17[-91]! : var75) >> (((!(var109[-72]!)) ? (((Duration() ~/ -27) * 0.1630176181675127) <= (var45 ~/ var75)) : var141[var75]!) ? (Int32x4.xyzy as int) : -94)) : (-47 & (Float32x4.zyyz as int))))) : (!(false)),
        var7[((var75).toUnsigned((~(38))) as int)]! : (0.1635753652177191 == new StringBuffer(26)),
        (~((Int32x4.yzxy as int))) : false,
        (Int32x4.wyzz as int) : ((((!((true ? (!((!(false)))) : false))) ? var135[var43]! : (0.060943990883936094 % (-(25))))).isNegative)
      }[var13[var75]!]! : (!(true)))) && var41) : true) ? -44 : (true ? var153[var83]! : 2147483649)) : (((-(-41))).isOdd)
    };
    var52 = TypeError();    return <double,int>{
      (var41 ? 0.5532908216442463 : var43) : ((++var75) ^ 6442450944),
      (-(var135[0.8467365616481484]!)) : 34,
      (var25[(Int32x4.wwwx as int)]! - var43) : var75
    };
  }


}

extension fooE3 on MapEntry<int, String> {
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  Map<int, double> foo3_Extension0(MapEntry<String, bool> par1, Map<String, String>? par2, WeakReference<bool>? par3, int par4){
    if (par4 >= 32) {
      return <int,double>{
        (Float32x4.yyxy as int) : (-((-((var43 + (false ? 0.9762844331231594 : (0.40038038271467247 - 0.9004289838352333))))))),
        (((RuneIterator.at('-kl9', 23)).movePrevious()) ? (-22 ?? (~(var9[(false ? 6 : 20)]!))) : ((var15[((44 << var75) >>> var7[41]!)]! ^ -4294967296) | (par4--))) : (var43 / ((-(var75)) - (var149['@']! ? par4 : 0.5678735460838678))),
        par4 : ((var27[(~((~((var75++)))))]!).x as double),
        24 : var25[4]!
      };
    }    if ((var125[(bool.fromEnvironment(var99[19]!))]! || false)) {
      var143 = <int,double>{
        (Float32x4.wxwy as int) : (((true ? (-((var43 - (var75 + var79)))) : var43) * var79) - 28)
      };
      if ((!((var41 & (new Duration() >= (-(Duration()))))))) {
        var147 = <int,String>{
          if (true)          (var75 & 12) : (((!(false)) ? false : ((var42 ?? true) ? ((0.3433813606643885).isNaN) : true)) ? var83 : 'A4pky')
          else           (var75++) : (var83 * 22)
        };
      } else {
        for (int loc0 = 0;loc0 < 30;loc0++){
          var23 = Float32List(11);
        }
      }
    }
    var145.forEach((loc0, loc1){
      var64 ??= (((Int32x4(3, 6, 40, 11)).flagY) ? var64 : var64);
      switch (((!((((((!(true)) ? var41 : var109[30]!) ? '\u2665' : var155[var155[var131[var41]!]!]!)).isNotEmpty))) ? (((var41 ? (var41 || true) : false) ? true : var41) ? (Int32x4.yxxx as int) : (--var75)) : (-(loc1)))){
        case 2241104929: {
          throw IntegerDivisionByZeroException();
          break;
        }
        case 2241104939: {
          var63 = StateError('f\u{1f600}oQ');
          break;
        }
        default: {
          var155 = var155;
          break;
        }
      }
    });    return <int,double>{
      (((')fRx' + 'K NG')).codeUnitAt((Float32x4.zyxz as int)) as int) : 0.3405003822636563,
      (var75 & var75) : (((sqrt2 as double) - var43) - (-11 + (-((false ? var75 : var79))))),
      36 : (-((true ? 0.9081410599456925 : 0.07965442127063238))),
      ((Uint64List(28)).length as int) : (tan(0.013124908478885589) as double),
      (++var75) : (((var129[((true ? var93[(var109[-10]! ? var97[24]! : var19[var17[-85]!]!)]! : false) & var41)]!).ceilToDouble() as double) % -70)
    };
  }

  Expando<double>? foo3_Extension1(Int32List? par1, int par2){
    if (par2 >= 28) {
      return ((((var149['i']! ? <int>{-62, (++var75), (~(27))} : <int>{(var75++), 37})).add(-23)) ? Expando<double>('OUZHi') : Expando<double>('XFAwyh'));
    }    print(new Expando<String>(''));
    var182 ??= MapEntry<String, bool>('p', false);    return Expando<double>('\u{1f600}T9\u2665UoC');
  }

  Set<double> foo3_Extension2(Deprecated par1, Map<double, double>? par2){
    /**
     ** Multi-line
     ** documentation comment.
     */
    throw FormatException('w-r\u2665rO', 23, 31);
  }


}

extension fooE4 on AssertionError {
  Map<int, int>? foo4_Extension0(RuneIterator? par1, Exception? par2, int par3){
    if (par3 >= 18) {
      return <int,int>{
        (~((var76 ?? 30))) : (false ? (Int32x4.wyzw as int) : (~(((!(var41)) ? var7[29]! : (Float32x4.yywz as int))))),
        ((0.90205541007857).floor() as int) : (-((Int32x4.ywzz as int))),
        (Float32x4.xyxw as int) : ((var83).length as int),
        (-59 ?? ((-(34)) << var137[(sqrt(var127[(var93[-66]! ? var133[var23[(-68 ~/ -30)]!]! : (bool.fromEnvironment('OP+-q\u{1f600}')))]!) as double)]!)) : (~(var113[(var41 ? par3 : -8)]!)),
        (var75++) : (Float32x4.xxyx as int),
        (--var75) : (var153[var83]! >> (-((--par3))))
      };
    }    var58 ??= IndexError(9, 24, '', '#0W nL', 15);    return var146;
  }

  AssertionError? foo4_Extension1(){
    if ((!(var41))) {
      var187 = MapEntry<String, String>('U\u26653 qm', 'q\u2665\u{1f600}');
    } else {
      try {
        var116 ??= var116;
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        return AssertionError(19);
      } finally {
        var141[((var75++) ^ (0 ~/ (true ? var43 : (true ? var43 : (-((var75 + 0.3358072139496324)))))))] = (!(false));
      }
      if (false) {
        var123 = WeakReference<String>('@wJZh\u{1f600}');
        var6 = ((var5).sublist(-78, ((var41 ? 13 : 18) ?? (true ? var76 : var76))));
      }
    }    return AssertionError(33);
  }

  @pragma("vm:prefer-inline")
  WeakReference<String>? foo4_Extension2(int par1){
    if (par1 >= 0) {
      return       var147.foo1_Extension1();
    }    /**
     ** Multi-line
     ** documentation comment.
     */
    throw Int32List(42);
  }


}

mixin class X0 {
  Int32x4List? fld0_0 = new Int32x4List(1);

  WeakReference<String>? foo0_0(StringBuffer par1, Map<bool, int>? par2) => var124;

@pragma('0p\u{1f600})8')
  Expando<int>? foo0_1(int par1){
    if (par1 >= 8) {
      return Expando<int>('FP\u2665\u{1f600}t');
    }    print(MapEntry<double, String>(0.6974505608777802, 'o\u{1f600}Aj1u'));    return (var133[0.8994254913649512]! ? var114 : var114);
  }

@override
  @pragma("vm:entry-point")
@pragma('SVt1ov')
  Uint64List call(Map<int, String>? par1, MapEntry<bool, int> par2){
    for (double loc0 in Float32List.fromList(<double>[0.5256252415430693, (var41 ? var25[8589934591]! : 0.22748114914642426), (-((((var43 - 33)).roundToDouble() as double))), (var95[(var113[-92]! >> 49)]! - 24)])){
      {
        Set<String> loc1 = (((RegExp('')).hasMatch('EQ\u{1f600}')) ? (((RuneIterator.at('h5#ypku', 13)).moveNext()) ? var107 : (false ? var107 : (true ? <String>{var155['7\u{1f600}&m']!, 'C', var147[((false ? var129[false]! : (--var75)) >> -98)]!} : var107))) : <String>{(var41 ? (var41 ? var83 : ')xT') : var155[var147[(false ? var75 : (var19[var11[(Int32x4.xyzw as int)]!]! >>> var75))]!]!), var131[(!(var109[var11[var75]!]!))]!});
        {
          int loc2 = 0;
          do {
            var159 = var159;
            var74 ??= var73;
          } while (++loc2 < 17);
        }

        {
          int loc2 = 41;
          while (--loc2 > 0){
            var113 = Expando<int>('PZo0Yk');
            var165 = (true ? MapEntry<double, bool>(0.6756083596539305, false) : MapEntry<double, bool>(0.8454650298618211, true));
          }
        }
      }
    }    return Uint64List(49);
  }

  void run() {
    print(<double>{0.170828023392131, 0.2562053149091079, 0.07995136169554351, 0.422829451156544});
  }
}

extension XE0 on X0 {
  UnsupportedError? foo0_Extension0(Float32x4List par1, MapEntry<String, String>? par2, int par3){
    if (par3 >= 42) {
      return UnsupportedError('Uh m6');
    }    // Single-line comment.
    throw     var37.foo0_Extension0(0);
  }

  @pragma("vm:never-inline")
  Int32List foo0_Extension1(WeakReference<bool> par1, Map<String, String> par2, Float32List? par3){
    print(var177);    return ((var15).sublist(-56, 37));
  }

  Int16List? foo0_Extension2(Map<String, double>? par1, Map<double, String> par2, Set<double>? par3, int par4){
    if (par4 >= 49) {
      return (Int16List.fromList(var7));
    }    switch ((Int32x4.zywz as int)){
      case 3611510193: {
        print(<bool>{(!(false))});
        break;
      }
      case 3611510202: {
        for (int loc0 = 0;loc0 < 9;loc0++){
          var153.forEach((loc1, loc2){
            switch ((~(((!(var41)) ? (var41 ? var7[((Int8List.fromList(Uint16List.fromList(Int8List(13)))).removeAt((~(loc2))) as int)]! : (-(var21[(false ? -85 : var17[loc0]!)]!))) : 20)))){
              case 284202751: {
                /// Single-line documentation comment.
                var49 = (var41 ? AssertionError(27) : AssertionError(29));
                break;
              }
              case 284202752: {
                var151.forEach((loc3, loc4){
                  var53 = IndexError(35, 22, '', 'E', 49);
                });
                break;
              }
              default: {
                switch (-61){
                  case 3539542784: {
                    try {
                      /// Single-line documentation comment.
                      var98 = (var13 + ((((true ? false : var125[(!(false))]!) ? true : true) && (var79 <= loc0)) ? ((Uri.parseIPv4Address((var99[var21[loc0]!]! + 'O(zQ7'))) + <int>[-89, -33]) : var9));
                    } on OutOfMemoryError {
                      oom();
                    } on StackOverflowError {
                      oom();
                    } catch (exception, stackTrace) {
((var105).clear());
                    } finally {
                      var156 = <String,String>{
                        's\u{1f600}+ \u2665f' : '',
                        'd!wz\u{1f600}' : 'yD8M690',
                        'r)' : 'h\u{1f600}',
                        'a' : 'JeEzq)'
                      };
                      print(Float32x4List(5));
                    }
                    break;
                  }
                  case 3539542788: {
                    if (true) {
((StringBuffer(9)).clear());
                      try {
                        var162 ??= MapEntry<bool, int>(true, 8);
                      } on OutOfMemoryError {
                        oom();
                      } on StackOverflowError {
                        oom();
                      } catch (exception, stackTrace) {
                        var177 = var177;
                        /*
                         * Multi-line
                         * comment.
                         */
                        var16 =                         foo0_Extension1(WeakReference<bool>(false), <String,String>{
                          '\u2665lNeQ7P' : 'Uq-N',
                          'gw7\u{1f600}\u2665l' : '(Xz5&-f',
                          '3' : 'N\u2665#\u{1f600}1'
                        }, var24);
                      } finally {
                        var23 = var23;
                        {
                          int loc3 = 0;
                          do {
                            var39 = new Deprecated('Wo\u2665');
                          } while (++loc3 < 2);
                        }

                      }
                    } else {
                      var78 ??= var78;
                    }
                    break;
                  }
                  case 3539542792: {
                    var6 = var6;
                    break;
                  }
                }
                break;
              }
            }
          });
          var3 = ByteData(0);
        }
        break;
      }
      default: {
        /// Single-line documentation comment.
        throw (((<int,String>{
          var13[var19[21]!]! : var115[(~(var75))]!,
          (~((var75++))) : var155['\u2665)M3']!,
          ((Int32x4.zwyz as int) ?? (Float32x4.xzwy as int)) : var155['c6']!
        }).isNotEmpty) ? (((var149[var99[-95]!]! ? <String>[('\u{1f600}5o' + ((var67).toString())), var155[var83]!] : var99) + var99) + <String>[var83, (base64Encode((var125[var41]! ? Uint8List(1) : var13)))]) : <String>[var131[true]!]);
        break;
      }
    }    return Int16List.fromList(Int32List(17));
  }


}

main() {
  try {
    foo0(<bool,double>{
      true : 0.26057258494531643,
      true : 0.67950871864961
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1(var100);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    foo2(var99, var125, <double>{0.5282476921531502, 0.028238319596792127});
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo2() throws');
  }
  try {
    fooE0(var37).foo0_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var37).foo0_Extension0() throws');
  }
  try {
    fooE0(var37).foo0_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var37).foo0_Extension1() throws');
  }
  try {
    var147.foo1_Extension0(null, var64, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var147.foo1_Extension0() throws');
  }
  try {
    var147.foo1_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var147.foo1_Extension1() throws');
  }
  try {
    (var147).foo1_Extension2((deprecated), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var147).foo1_Extension2() throws');
  }
  try {
    var159.foo2_Extension0(<String,double>{
      'KBmEw' : 0.8261779547600148,
      'o' : 0.49074212678391316,
      '2\u{1f600}YccG!' : 0.9021625289873775
    }, <int,bool>{
      -84 : true
    }, <String>{'pJ\u{1f600}', '', 'C75', 'R M'}, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var159.foo2_Extension0() throws');
  }
  try {
    var159.foo2_Extension1(var127, var11, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var159.foo2_Extension1() throws');
  }
  try {
    var179.foo3_Extension0(var181, var156, WeakReference<bool>(true), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var179.foo3_Extension0() throws');
  }
  try {
    var179.foo3_Extension1(var16, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var179.foo3_Extension1() throws');
  }
  try {
    var179.foo3_Extension2(var39, var136);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var179.foo3_Extension2() throws');
  }
  try {
    fooE4(var49).foo4_Extension0(var88, var73, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var49).foo4_Extension0() throws');
  }
  try {
    fooE4(var49).foo4_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var49).foo4_Extension1() throws');
  }
  try {
    fooE4(var49).foo4_Extension2(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var49).foo4_Extension2() throws');
  }

  try {
    X0().foo0_0(new StringBuffer(27), <bool,int>{
      true : 0,
      false : 4294967295,
      false : 47,
      false : 17,
      true : 25
    });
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
    X0()(<int,String>{
      -97 : 'ffqMC',
      24 : 'TA!Sg3\u{1f600}'
    }, MapEntry<bool, int>(false, 8));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    (X0()).foo0_Extension0(new Float32x4List(10), (var109[-25]! ? MapEntry<String, String>('', '@g\u2665z') : MapEntry<String, String>('8S', '68p')), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X0()).foo0_Extension0 throws');
  }
  try {
    X0().foo0_Extension1(var117, <String,String>{
      'V' : '5\u2665',
      'FIs\u2665' : '3(\u26655n',
      '' : 'MG-yec'
    }, Float32List.fromList(Float32List(6)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension1 throws');
  }
  try {
    (X0()).foo0_Extension2(<String,double>{
      '\u{1f600}g\u2665aFk\u2665' : 0.11680015051129944,
      '9z\u2665e' : 0.733829212478715,
      '3qL' : 0.18370105064026832,
      '7' : 0.9900618992536024,
      '\u2665Mm\u{1f600}' : 0.7116247981473368
    }, var139, var104, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X0()).foo0_Extension2 throws');
  }
  try {
    X0().run();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().run() throws');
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