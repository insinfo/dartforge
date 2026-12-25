// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 56 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Float64x2 var0 = Float64x2.fromFloat32x4(Float32x4(0.7420415656830149, 0.5328597430534959, 0.8998604081552387, 0.8190584417281044));
Endian var1 = (Endian.host);
Endian? var2 = (Endian.host);
ByteData var3 = ByteData(15);
ByteData? var4 = ByteData(19);
Int8List var5 = Int8List.fromList(Uint32List(46));
Int8List? var6 = Int8List(5);
Uint8List var7 = Uint8List(48);
Uint8List? var8 = Uint8List(20);
Uint8ClampedList var9 = Uint8ClampedList.fromList(Uint32List(32));
Uint8ClampedList? var10 = Uint8ClampedList(19);
Int16List var11 = Int16List(47);
Int16List? var12 = Int16List(12);
Uint16List var13 = Uint16List(8);
Uint16List? var14 = Uint16List(10);
Int32List var15 = Int32List.fromList(Int16List(2));
Int32List? var16 = new Int32List(35);
Uint32List var17 = Uint32List.fromList(Int64List.fromList(Uint8ClampedList.fromList(Int8List(13))));
Uint32List? var18 = Uint32List.fromList(Uint16List.fromList(Uint8List.fromList(new Uint8ClampedList(8))));
Int64List var19 = new Int64List(3);
Int64List? var20 = Int64List.fromList(Uint16List.fromList(Uint8List.fromList(Uint8List.fromList(new Uint32List(16)))));
Uint64List var21 = Uint64List.fromList(Uint32List(30));
Uint64List? var22 = Uint64List.fromList(Int8List.fromList(Int64List.fromList(Int8List(9))));
Float32List var23 = Float32List.fromList(Float32List(45));
Float32List? var24 = Float32List.fromList(Float32List(6));
Float64List var25 = Float64List.fromList(<double>[0.18471363483271164, 0.009068019552857964, 0.09253521011132182, 0.4854097934864775, 0.06986116871436487, 0.5042903880789728]);
Float64List? var26 = Float64List(28);
Float32x4List var27 = Float32x4List(34);
Float32x4List? var28 = Float32x4List(29);
Int32x4List var29 = Int32x4List(44);
Int32x4List? var30 = Int32x4List(40);
Float64x2List var31 = Float64x2List(21);
Float64x2List? var32 = Float64x2List(6);
Float32x4 var33 = Float32x4.zero();
Float32x4? var34 = Float32x4.fromFloat64x2(Float64x2.zero());
Int32x4 var35 = Int32x4.bool(true, false, true, false);
Int32x4? var36 = Int32x4.bool(false, false, true, true);
Float64x2 var37 = Float64x2.splat(0.7946403728856893);
Float64x2? var38 = Float64x2.fromFloat32x4(Float32x4(0.4873950995425065, 0.9016129483632709, 0.38023526533611385, 0.04720149801187323));
Deprecated var39 = Deprecated('');
Deprecated? var40 = Deprecated('SaS');
bool var41 = false;
bool? var42 = false;
double var43 = 0.028885797347425246;
double? var44 = 0.05401912416172028;
Duration var45 = Duration();
Duration? var46 = Duration();
Error var47 = Error();
Error? var48 = Error();
AssertionError var49 = AssertionError(31);
AssertionError? var50 = AssertionError(36);
TypeError var51 = TypeError();
TypeError? var52 = TypeError();
ArgumentError var53 = ArgumentError.notNull('&vL\u{1f600}8m');
ArgumentError? var54 = ArgumentError.notNull('M');
RangeError var55 = RangeError(19);
RangeError? var56 = RangeError.range(36, 23, 36, 'lH', 'Y\u26651\u2665\u2665');
IndexError var57 = IndexError.withLength(23, 11);
IndexError? var58 = IndexError.withLength(2, 12);
UnsupportedError var59 = UnsupportedError('ajS7xe7');
UnsupportedError? var60 = UnsupportedError('\u2665xWD');
UnimplementedError var61 = UnimplementedError('a(nx');
UnimplementedError? var62 = UnimplementedError('1xXXh(I');
StateError var63 = StateError('Rl');
StateError? var64 = new StateError('X');
ConcurrentModificationError var65 = ConcurrentModificationError(10);
ConcurrentModificationError? var66 = ConcurrentModificationError(10);
StackOverflowError var67 = StackOverflowError();
StackOverflowError? var68 = StackOverflowError();
Exception var69 = new Exception(25);
Exception? var70 = Exception(6);
FormatException var71 = FormatException('HmYQ1', 20, 9);
FormatException? var72 = FormatException('p1', 42, 29);
IntegerDivisionByZeroException var73 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var74 = IntegerDivisionByZeroException();
int var75 = -69;
int? var76 = -96;
Null var77 = null;
Null? var78 = null;
num var79 = 41;
num? var80 = 0.8169699852230315;
RegExp var81 = RegExp('');
RegExp? var82 = RegExp('&vxCvk-');
String var83 = '';
String? var84 = 'Bi-RdSX';
Runes var85 = Runes('zz');
Runes? var86 = new Runes('yy');
RuneIterator var87 = RuneIterator.at('-', 38);
RuneIterator? var88 = RuneIterator('kX');
StringBuffer var89 = StringBuffer(16);
StringBuffer? var90 = StringBuffer(42);
Symbol var91 = Symbol('v\u{1f600})');
Symbol? var92 = Symbol('kX))3q');
List<bool> var93 = <bool>[true, true, true, false];
List<bool>? var94 = <bool>[false, true, true, false, false, true];
List<double> var95 = <double>[0.934234049285088];
List<double>? var96 = Float32List.fromList(<double>[0.5344120083137518, 0.6357138306782483]);
List<int> var97 = Uint8List.fromList(Uint64List(0));
List<int>? var98 = Uint32List.fromList(new Uint32List(2));
List<String> var99 = <String>['', 'q\u2665d', '&tmw'];
List<String>? var100 = <String>['P(K\u{1f600}'];
Set<bool> var101 = <bool>{true, true, true, true};
Set<bool>? var102 = <bool>{false};
Set<double> var103 = <double>{0.4919645433264249, 0.07896974866472306, 0.7874988283093739, 0.9455108922673766};
Set<double>? var104 = <double>{0.6769101369011482};
Set<int> var105 = <int>{-53, for (int loc0 in <int>[-46, -61, 22, -53])
-1, 41};
Set<int>? var106 = <int>{-88, -58};
Set<String> var107 = <String>{'!', '\u{1f600}UmI'};
Set<String>? var108 = <String>{'kw', 'p\u{1f600}5)ks', 'fS\u2665NY', 'Jt&\u26653', '#&ghB\u2665'};
Expando<bool> var109 = Expando<bool>('\u2665fqrU-');
Expando<bool>? var110 = Expando<bool>(')id7d');
Expando<double> var111 = Expando<double>('#mZrJsc');
Expando<double>? var112 = Expando<double>('egCe');
Expando<int> var113 = Expando<int>('');
Expando<int>? var114 = Expando<int>('h6');
Expando<String> var115 = Expando<String>('Ud1JHu');
Expando<String>? var116 = Expando<String>('N');
WeakReference<bool> var117 = WeakReference<bool>(false);
WeakReference<bool>? var118 = WeakReference<bool>(false);
WeakReference<double> var119 = new WeakReference<double>(0.7635632936560496);
WeakReference<double>? var120 = WeakReference<double>(0.2344391613420468);
WeakReference<int> var121 = WeakReference<int>(28);
WeakReference<int>? var122 = WeakReference<int>(5);
WeakReference<String> var123 = WeakReference<String>('o');
WeakReference<String>? var124 = WeakReference<String>('LL\u2665zC9');
Map<bool, bool> var125 = <bool,bool>{
  false : false,
  true : false,
  true : false,
  true : true,
  false : false
};
Map<bool, bool>? var126 = <bool,bool>{
  true : false,
  true : false,
  false : false
};
Map<bool, double> var127 = <bool,double>{
  false : 0.6431954954419291,
  false : 0.6842309706981481,
  false : 0.8598058596571407,
  false : 0.21502857466740322
};
Map<bool, double>? var128 = <bool,double>{
  false : 0.536097156657301,
  true : 0.009518657956891108,
  true : 0.5750171670346229
};
Map<bool, int> var129 = <bool,int>{
  true : -6,
  false : -50,
  true : 6442450944,
  false : -27
};
Map<bool, int>? var130 = <bool,int>{
  false : -73,
  true : -74,
  false : -39,
  false : -90
};
Map<bool, String> var131 = <bool,String>{
  false : 'I\u2665',
  false : ''
};
Map<bool, String>? var132 = <bool,String>{
  false : 'LzZbB2Q',
  true : '-!KBMj',
  false : 'p',
  false : 'BlN0VD',
  true : 'md1\u2665',
  true : 'l)'
};
Map<double, bool> var133 = <double,bool>{
  0.5372572129802153 : true,
  0.563446135171398 : true
};
Map<double, bool>? var134 = <double,bool>{
  0.5090117576377791 : false,
  0.7854337163488373 : true,
  0.020644984005868672 : false
};
Map<double, double> var135 = <double,double>{
  0.9424385017654113 : 0.751423131901702,
  0.6461363260139901 : 0.009771813031165477,
  0.9218098727324421 : 0.44381413155938365,
  0.8817950685253081 : 0.3673926986756376
};
Map<double, double>? var136 = <double,double>{
  0.8142048167241567 : 0.5876079825675318,
  0.6602624740617203 : 0.600134724786265,
  0.2888062441379171 : 0.8724507566331925,
  0.17495892252853495 : 0.8099443279303039,
  0.0061021752156784625 : 0.37333991718703174,
  0.18115092561300805 : 0.2944083900282981
};
Map<double, int> var137 = <double,int>{
  0.7662517085723223 : 8589934591,
  0.8479484329603761 : 12
};
Map<double, int>? var138 = <double,int>{
  0.5254541068815459 : -26
};
Map<double, String> var139 = <double,String>{
  0.818010440472936 : '14Q\u2665x'
};
Map<double, String>? var140 = <double,String>{
  0.6124249625836304 : 'dFQP\u2665 !',
  0.030924650610741344 : 'g+t',
  0.7178453738018679 : '\u2665kN0\u{1f600}Q',
  0.7190329653708313 : ' X3D\u{1f600}k'
};
Map<int, bool> var141 = <int,bool>{
  -56 : false,
  4294967297 : true,
  -31 : false,
  -19 : true,
  7 : false
};
Map<int, bool>? var142 = <int,bool>{
  44 : false,
  -87 : true,
  -47 : true,
  -67 : false,
  -7 : true,
  -77 : false
};
Map<int, double> var143 = <int,double>{
  26 : 0.012329015430510903,
  -39 : 0.008208386027720116,
  48 : 0.9746001430055904,
  -45 : 0.6150945957518706,
  10 : 0.199667750907362
};
Map<int, double>? var144 = <int,double>{
  9007199254740991 : 0.8795947001472977,
  1 : 0.816842589077374,
  2147483647 : 0.46000560217670217,
  33 : 0.9200658790983138,
  -22 : 0.0724058719079963,
  -12 : 0.6199240559443554
};
Map<int, int> var145 = <int,int>{
  -27 : -38,
  18 : 2,
  -98 : 33,
  -56 : 2147483648,
  -81 : 35,
  -2147483649 : 44
};
Map<int, int>? var146 = <int,int>{
  22 : -4294967295
};
Map<int, String> var147 = <int,String>{
  35 : '6\u2665T',
  -31 : 'tq\u2665T',
  6 : '6j)K3O5'
};
Map<int, String>? var148 = <int,String>{
  45 : '0D\u{1f600}+WE',
  49 : 'Yj\u2665iH!',
  -1 : 'x5',
  for (int loc0 = 0;
loc0 < 1;loc0++)
  45 : '\u2665S'
};
Map<String, bool> var149 = <String,bool>{
  'w67IW@' : true
};
Map<String, bool>? var150 = <String,bool>{
  '-\u26658g' : false,
  'uzUwBR\u{1f600}' : false,
  'Y\u2665\u2665' : false,
  'vR0HY' : false
};
Map<String, double> var151 = <String,double>{
  'T1d' : 0.06642741722886825,
  '' : 0.39132336532442114,
  'We2KN' : 0.3368757890039562
};
Map<String, double>? var152 = <String,double>{
  'A\u{1f600}8iIK8' : 0.5648859458801004,
  ')#zhe' : 0.8436774850034646,
  'mkmzb' : 0.07236130746692837,
  'ymi\u2665e' : 0.9477684556625638,
  'H2' : 0.29608898404503503,
  'oa' : 0.1068263775034426
};
Map<String, int> var153 = <String,int>{
  'G' : -98
};
Map<String, int>? var154 = <String,int>{
  '' : 1,
  'qzz(iH' : 38
};
Map<String, String> var155 = <String,String>{
  'q-&\u26651' : '3RPPA@',
  'NLX7Y1\u2665' : 'Xn'
};
Map<String, String>? var156 = <String,String>{
  't)\u{1f600} ' : '8q\u2665',
  'Ws' : 'kTD\u{1f600}D',
  '' : 'R@qI',
  'L9fz\u2665' : 'jD',
  '#lS7' : 'TQuC'
};
MapEntry<bool, bool> var157 = new MapEntry<bool, bool>(true, true);
MapEntry<bool, bool>? var158 = MapEntry<bool, bool>(false, true);
MapEntry<bool, double> var159 = MapEntry<bool, double>(true, 0.5040274205057248);
MapEntry<bool, double>? var160 = MapEntry<bool, double>(true, 0.6805244143023417);
MapEntry<bool, int> var161 = new MapEntry<bool, int>(true, 15);
MapEntry<bool, int>? var162 = MapEntry<bool, int>(true, 43);
MapEntry<bool, String> var163 = MapEntry<bool, String>(false, 'E#\u26651p');
MapEntry<bool, String>? var164 = MapEntry<bool, String>(true, '');
MapEntry<double, bool> var165 = new MapEntry<double, bool>(0.10144836887943554, true);
MapEntry<double, bool>? var166 = MapEntry<double, bool>(0.18567197718379247, false);
MapEntry<double, double> var167 = MapEntry<double, double>(0.7087215315522277, 0.11532568222318673);
MapEntry<double, double>? var168 = MapEntry<double, double>(0.7414569775047453, 0.7313682967599645);
MapEntry<double, int> var169 = MapEntry<double, int>(0.44514619801205646, 3);
MapEntry<double, int>? var170 = MapEntry<double, int>(0.6055965291087777, 28);
MapEntry<double, String> var171 = MapEntry<double, String>(0.6184869109853552, '\u{1f600}ZET!c');
MapEntry<double, String>? var172 = MapEntry<double, String>(0.12937990102229313, '\u{1f600}zMHzb');
MapEntry<int, bool> var173 = MapEntry<int, bool>(36, true);
MapEntry<int, bool>? var174 = MapEntry<int, bool>(41, true);
MapEntry<int, double> var175 = MapEntry<int, double>(18, 0.37911595438839985);
MapEntry<int, double>? var176 = new MapEntry<int, double>(0, 0.8603534246593714);
MapEntry<int, int> var177 = MapEntry<int, int>(21, 38);
MapEntry<int, int>? var178 = new MapEntry<int, int>(11, 4);
MapEntry<int, String> var179 = MapEntry<int, String>(23, 'PR(');
MapEntry<int, String>? var180 = MapEntry<int, String>(8, '');
MapEntry<String, bool> var181 = MapEntry<String, bool>('', false);
MapEntry<String, bool>? var182 = MapEntry<String, bool>('5LRt', false);
MapEntry<String, double> var183 = MapEntry<String, double>('s(H', 0.3801595384444093);
MapEntry<String, double>? var184 = new MapEntry<String, double>('(ze', 0.48026194708491665);
MapEntry<String, int> var185 = MapEntry<String, int>('+QhF(2-', 39);
MapEntry<String, int>? var186 = MapEntry<String, int>('iPV', 4);
MapEntry<String, String> var187 = MapEntry<String, String>('6(j@\u{1f600}6H', '@');
MapEntry<String, String>? var188 = MapEntry<String, String>('-u-', 'Rq@ahod');

@pragma("vm:always-consider-inlining")
@pragma("vm:entry-point")
@pragma("vm:prefer-inline")
@pragma('rzEte\u{1f600}')
RuneIterator? foo0(int par1){
  for (int loc0 in ((var19).sublist((var113[(var76 ?? (((log2e as double)).truncate() as int))]! | (par1--)), null))){
(((var93[(-(-24))]! ? <int>{-8, (Float32x4.ywwx as int), loc0} : var105)).clear());
  }  return (((('B').runes)).iterator);
}

Map<int, int> foo1(Map<int, bool> par1, int par2){
  if (par2 >= 6) {
    return (true ? <int,int>{
      27 : (24 >>> (var75--)),
      9007199254740992 : (Float32x4.zyxw as int),
      (-(var75)) : var75,
      (-(var75)) : ((var111[var113[var19[-5]!]!]!).ceil() as int),
      var75 : var13[-32]!
    } : <int,int>{
      par2 : (-((~(44)))),
      4294967296 : (++var75),
      (29 >>> (var41 ? ((var133[(-(var43))]! || ((var29[-62]!).flagX)) ? 41 : var75) : -44)) : 22
    });
  }  throw (((var41 || var93[(Int32x4.zyyz as int)]!) ? (-((var43 + 0.8683769177508669))) : 0.2238637955806696) + ((-((-33 - (0.982833098746368 * (var41 ? (0.49039872810129925 % 0.25330188118422925) : 0.6835435029610345))))) - var79));
}

@pragma("vm:never-inline")
@pragma("vm:prefer-inline")
Int8List? foo2(Int16List par1, TypeError par2, ArgumentError par3){
  {
    int loc0 = 46;
    while (--loc0 > 0){
      print(var61);
      for (int loc1 = 0;loc1 < 48;loc1++){
        var119 = ((!(var93[(-(24))]!)) ? ((!(var149[var83]!)) ? WeakReference<double>(0.9457927734696624) : (((<int>{-45}).add(40)) ? var119 : new WeakReference<double>(0.6420142581395523))) : var119);
        var124 ??= WeakReference<String>('xa+Tl');
      }
    }
  }
  throw <double,String>{
    (((Float32List(40) == var15) ? (0.47386327959531227 - var79) : 0.3394938095997768) - 0.28942270823922345) : (('f').replaceRange((false ? var75 : var75), var76, var83)),
    (-(var43)) : '\u26651d',
    (-((var43 + (false ? var43 : var43)))) : var115[((false ? var125[(!(var133[0.5357624156841807]!))]! : ((((var41 ? false : false) ? Int32x4(28, 47, 24, 20) : Int32x4.bool(false, false, true, false))).flagW)) ? (~(var5[-69]!)) : var75)]!
  };
}

MapEntry<bool, bool>? foo3(MapEntry<String, double> par1, MapEntry<double, String>? par2, int par3){
  if (par3 >= 18) {
    return MapEntry<bool, bool>(true, true);
  }  /// Single-line documentation comment.
  var121 = WeakReference<int>(46);
  print(Float64List(2));  return MapEntry<bool, bool>(true, false);
}

extension fooE0 on Set<int> {
@pragma('g\u2665zTKk')
  WeakReference<double>? foo0_Extension0(MapEntry<bool, double> par1, int par2){
    if (par2 >= 22) {
      return var120;
    }    throw var31;
  }


}

extension fooE1 on Deprecated {
  Map<String, bool> foo1_Extension0(UnsupportedError? par1, FormatException? par2){
    print(Int16List.fromList(Int16List(9)));
    {
      int loc0 = 11;
      while (--loc0 > 0){
        try {
          var49 = new AssertionError(15);
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var13 = Uint16List(23);
        }
        switch (((~(((!(((RegExp('q')).isDotAll))) ? (var75 ^ -14) : (var75++)))) ^ -46)){
          case 333492012: {
            /// Single-line documentation comment.
            var178 ??= MapEntry<int, int>(14, 16);
            break;
          }
          case 333492017: {
            if ((true | (false & true))) {
              var19 = ((Int64List.fromList(Int8List.fromList(Uint8List.fromList(Uint16List(46))))).sublist(-7, ((!(((var83).endsWith('eeK')))) ? (Int32x4.zyzw as int) : ((!(((<int,String>{
                loc0 : 'JQLVI@',
                0 : 'I-&7d'
              }).isEmpty))) ? var76 : var76))));
              /// Single-line documentation comment.
              try {
                var1 = (Endian.host);
((var89).writeCharCode((-6 | ((true ? false : (((var35 & var35)).flagZ)) ? loc0 : (-(loc0))))));
              } on OutOfMemoryError {
                oom();
              } on StackOverflowError {
                oom();
              } catch (exception, stackTrace) {
                var58 = (((((-((sin(0.7443750407400411) as double)))).isInfinite) ^ false) ? var57 : IndexError(8, 46, '\u2665', 'bl', 42));
                var181 = var181;
              }
            }
            break;
          }
          case 333492022: {
            if ((!(true))) {
              var102 = var101;
              throw (var149[(((-(var45)) <= Duration()) ? 'khy' : (Uri.decodeQueryComponent('@YXQ\u2665\u{1f600}')))]! ? FormatException('DN1P3', 41, 4) : var69);
            }
            break;
          }
        }
      }
    }    return <String,bool>{
      (var84 ?? (Uri.decodeComponent((true ? 'b\u2665o)' : '#kPbL')))) : (!(((RegExp('d\u{1f600}')).isDotAll))),
      '-s' : ((var81).isDotAll),
      '\u{1f600}7a&' : (!((!(((Duration() - var45) < Duration()))))),
      'fC&#N0' : (var41 ? (((var41 ? var43 : var143[29]!)).isFinite) : ((Int32x4.fromFloat32x4Bits(Float32x4.splat(0.5998915386316824))).flagW)),
      ((UnimplementedError('vdP4')).toString()) : ((bool.hasEnvironment('Y')) ? var149[var83]! : (var42 ?? (false ? false : var41))),
      (Uri.decodeFull('K')) : false
    };
  }

  Exception? foo1_Extension1(Float64x2List par1, int par2){
    if (par2 >= 0) {
      return Exception(36);
    }    switch (var137[var43]!){
      case 2824879034: {
        try {
          {
            Map<bool, bool>? loc0 = <bool,bool>{
              false : ((0.1841676297409408).isNaN),
              (false ? (!(true)) : (!(false))) : var93[(true ? (++var75) : var75)]!,
              (!(false)) : (!(((var89).isEmpty))),
              false : ((((!(var41)) ? <int,String>{
                -75 : var147[var9[(-(((var11 == ArgumentError.value(24, 'o!', 31)) ? var13[47]! : -96)))]!]!,
                var97[((var145[11]! & var19[var75]!) >>> 27)]! : (Uri.decodeComponent(((0.49831612827014415).toStringAsExponential(-61)))),
                var11[38]! : 'hH'
              } : <int,String>{
                (-((-(var75)))) : var99[-97]!
              })).isEmpty),
              (Symbol('BN\u2665cs\u{1f600}J') == <String>{(true ? '\u{1f600}3' : var115[-26]!), (var125[var41]! ? (false ? ((IndexError(12, 20, '4v\u{1f600}e', 'sPoFsD', 22)).toString()) : var83) : '\u{1f600}S+\u{1f600}r7'), 'J\u{1f600}\u{1f600}r'}) : (!(true)),
              ((RegExp('95')).isUnicode) : false
            };
            {
              Map<bool, double>? loc1 = <bool,double>{
                true : 0.5667684850577529,
                (!(var133[var127[true]!]!)) : 0.7179307172932731
              };
              try {
                var147 = var147;
              } on OutOfMemoryError {
                oom();
              } on StackOverflowError {
                oom();
              } catch (exception, stackTrace) {
                var130 = <bool,int>{
                  var41 : -53,
                  ((!(var109[var11[-52]!]!)) ? false : (((var41 ? var41 : ((var83).isNotEmpty)) && true) ? (false ? true : var125[(var41 & true)]!) : (var42 ?? true))) : (var75++),
                  var141[(Float32x4.ywzw as int)]! : -26,
                  var125[(var43 <= (28 - var79))]! : ((var75++) & ((++var75) ^ (~(var75)))),
                  (!((!(var109[(-(47))]!)))) : 25
                };
                var133 = <double,bool>{
                  ((false ? 0.3341580660408342 : var43) * 21) : (<double,bool>{
                    (-(var43)) : (!(((var125[true]! ? var45 : var45) < Duration()))),
                    0.7668928052404691 : (!(var41)),
                    var43 : ((bool.parse('(g')) ? var133[((var91 == <bool,double>{
                      false : ((0.7036237331751701 ?? (-(0.2752367827162062))) ?? var43)
                    }) ? 0.5326799736493608 : 0.656592379498438)]! : (false ? var41 : ((6442450943).isEven))),
                    ((!((((var41 ? var147 : var147)).isEmpty))) ? (var135[var43]! * var79) : (var43 * var79)) : var41,
                    var135[0.6536019127238908]! : (true ? true : ((var109[(Float32x4.ywzx as int)]! ? false : true) | true)),
                    var43 : (bool.fromEnvironment((Uri.encodeFull((Uri.decodeComponent('5li4eY')))))),
                    (((false ?? false) ? false : false) ? 0.8086526007221725 : (-(0.225433750515311))) : var41
                  }[var111[(-((-63 | var75)))]!]! ? (Duration() <= new Duration()) : (((Int32x4(28, 36, 28, 21) & var29[-76]!)).flagY)),
                  0.97165340439967 : (false ? (!((false ? false : false))) : true),
                  ((11).truncateToDouble() as double) : (bool.hasEnvironment((SetBase.setToString(((var41 ^ false) ? <int>{(11 ^ var75)} : var105)))))
                };
              } finally {
                var23 = Float32List.fromList(Float32List(16));
              }
              // Single-line comment.
              par1 = Float64x2List(30);
            }
            print(var71);
          }
((StringBuffer(33)).clear());
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          par1[(var75++)] -= (false ? ((((Int32x4.fromFloat32x4Bits(Float32x4.fromFloat64x2(Float64x2.zero()))).flagW) ? false : var93[var75]!) ? (var109[(var41 ? -42 : (var75--))]! ? Float64x2.zero() : ((Float64x2.fromFloat32x4(new Float32x4(0.3258040129003963, 0.5685424935230702, 0.8892542074983871, 0.4069223275470224))).min(Float64x2(0.3955558528311668, 0.23317187417837415)))) : Float64x2(0.022269645868606025, 0.8456234564802649)) : ((((true ? ((Duration() < var45) ? var0 : par1[13]!) : (var93[var75]! ? Float64x2.fromFloat32x4(Float32x4.splat(0.30183235644705253)) : par1[var75]!))).max(var0)) * ((!((!((true ? (true || var109[var75]!) : false))))) ? (-((-((Float64x2.zero() + (false ? (Float64x2.zero()) : Float64x2.splat(0.7230730308655402))))))) : Float64x2.zero())));
          throw ((((var43 > 0.6321093381063034) ? ((var45 > Duration()) ? var27 : ((Float32x4List(32)).sublist(var7[(-(var5[27]!))]!, var76))) : Float32x4List(46))).sublist(33, (49 ?? (false ? (Float32x4.wzzw as int) : (Float32x4.xzzz as int)))));
        }
        break;
      }
      case 2824879039: {
        switch (0){
          case 2301535907: {
            var6 = var6;
            break;
          }
          case 2301535912: {
            throw var129;
            break;
          }
          default: {
            {
              Map<double, bool> loc0 = (((var87).movePrevious()) ? <double,bool>{
                var43 : (var133[((!(((true ? var45 : Duration()) >= Duration()))) ? 0.8432335503282458 : 0.7755013535425822)]! ? (!(var41)) : ((var127[(true ? var149[(var149[var83]! ? 's f' : '-QKlX2b')]! : (('').endsWith(var83)))]!).isNegative)),
                (pi as double) : false,
                (-(0.6962633396971026)) : var41,
                var43 : false
              } : (((RegExp('@ZT')).hasMatch(var83)) ? <double,bool>{
                ((!(false)) ? var151[var83]! : 0.4512011059721692) : var41,
                ((var111[40]!).roundToDouble() as double) : true,
                ((0.5171415467413631).floorToDouble() as double) : var41,
                var151['st']! : var141[var9[var75]!]!,
                var23[var75]! : false
              } : (true ? var133 : <double,bool>{
                var43 : var41,
                0.45095122333159365 : false,
                0.1991996685336752 : var149[var83]!,
                (true ? (((-(var95[42]!))).roundToDouble() as double) : 0.8488995144205077) : false
              })));
              // Single-line comment.
              throw <int,int>{
                (var75++) : ((var75--) >>> (~(var145[4294967296]!))),
                9007199254740991 : (-((var75++)))
              };
            }
            break;
          }
        }
        break;
      }
      case 2824879044: {
        {
          int loc0 = 47;
          while (--loc0 > 0){
            /*
             * Multi-line
             * comment.
             */
            return ((!(var41)) ? Exception(32) : var73);
          }
        }
        break;
      }
    }
    throw MapEntry<bool, bool>(true, true);
  }

  @pragma("vm:prefer-inline")
  Int32x4 foo1_Extension2() => var35;


}

extension fooE2 on WeakReference<double> {
  ConcurrentModificationError? foo2_Extension0(Endian par1, Duration par2){
    try {
      return var66;
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      var149 = <String,bool>{
        var147[(false ? (false ? var5[var75]! : (false ? ((~(var5[var75]!)) >>> -2147483648) : 23)) : (var41 ? -97 : (Float32x4.wxxy as int)))]! : (var41 ? var125[(true || var41)]! : false),
        '#ErcE' : ((((((RegExp('cav5FY')).isUnicode) ? (false ^ (true ? (((var41 ? var89 : var89)).isEmpty) : var125[(((StringBuffer(17)).isEmpty) && var149[('T' + '98Wnw')]!)]!)) : false) ? (((('9vBu1').isNotEmpty) ? (-(var43)) : var43) + var79) : var151['Jz\u2665o\u{1f600}A0']!)).isNegative),
        ((((<int>{(-((false ? -39 : (-8 | 33)))), -24, var75}).add(7)) ? '!x@r' : (var41 ? var84 : var84)) ?? (var83 * 47)) : (!(false)),
        ((((true ? (!(true)) : (!(true))) ? var87 : (var141[var19[var75]!]! ? var87 : var87))).string) : (var41 ? true : ((Float32List.fromList(Float64List(43)) == (false ? var143 : var149)) ^ (var125[(!(false))]! ? var41 : (!(false))))),
        ((true ? '' : var115[var75]!) * 39) : ((var41 ? var41 : var149[var83]!) ? ((RegExp('hiHGE')).isMultiLine) : var149[((ArgumentError.value(22, ')', 2)).toString())]!)
      };
    }    return ConcurrentModificationError(2);
  }


}

extension fooE3 on TypeError {
  @pragma("vm:entry-point")
  Endian foo3_Extension0(int par1){
    if (par1 >= 41) {
      return var1;
    }    var149 = <String,bool>{
      '633' : var41,
      ((RuneIterator('#\u{1f600}iw')).currentAsString) : var93[(--var75)]!,
      '&fe(' : var41,
      ((true ? (!(false)) : var149['\u{1f600}ev']!) ? (((var89).isEmpty) ? 'XuX1' : 'g2fN') : 'C(') : (!(((var75).isEven)))
    };
    var95 = Float64List.fromList(Float64List(38));    return (((!(false)) ? var141[((var75--) >>> var75)]! : false) ? ((!((var41 & true))) ?     fooE3(var51).foo3_Extension0(par1 + 1) : (true ? (Endian.big) : (Endian.big))) : (Endian.host));
  }

  @pragma("vm:entry-point")
  Set<String> foo3_Extension1(int par1){
    if (par1 >= 43) {
      return var107;
    }    var168 ??= var167;    return <String>{(RegExp.escape('t4(j7\u2665K')), ((var17[(++var75)]!).toRadixString(-72)), 'swE', (base64Encode(var5)), ((var57).toString()), (false ? '' : 'B\u2665iW\u2665')};
  }

  UnsupportedError? foo3_Extension2(Map<int, double>? par1){
    print(<String>{var83, ((!(false)) ? (var115[(~((((!(true)) ? var41 : var41) ? 2147483648 : -86)))]! + (((((<int>{var113[-8]!}).add(45)) ? var75 : (var43 - (-59 % var79))) <= 0) ? ((0.6148000796873001).toStringAsFixed((Float32x4.yxzy as int))) : 'o')) : '\u2665x'), ((Uri.decodeComponent(var147[(++var75)]!)) * 23), var115[(++var75)]!});    return var61;
  }


}

extension fooE4 on num {
  @pragma("vm:entry-point")
  Expando<bool> foo4_Extension0(RegExp par1, MapEntry<String, bool>? par2){
    {
      Float32x4List? loc0 = var28;
      {
        int loc1 = 32;
        while (--loc1 > 0){
          try {
            var155.forEach((loc2, loc3){
              if (var41) {
                var54 = (((Int32x4.bool(true, false, false, false)).flagZ) ? var55 : new IndexError(41, 30, 'y!xFvey', 'vcs)', 17));
              } else {
                /*
                 * Multi-line
                 * comment.
                 */
                {
                  int loc4 = 0;
                  do {
                    var10 = ((var9).sublist(43, var76));
                  } while (++loc4 < 32);
                }

                var55 = IndexError(34, 17, 'eW6KLT', 'Nt9!mzz', 15);
              }
              /*
               * Multi-line
               * comment.
               */
(((Uri.parseIPv6Address(var115[(true ? -99 : var75)]!, -67, 9007199254740991))).fillRange(var7[var153[loc3]!]!, loc1, (42 ?? var76)));
            });
            var180 = MapEntry<int, String>(49, 'd8idOR#');
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            if (false) {
              var43 /= 0.46357711808262503;
            } else {
              if ((((Duration() ?? (var41 ? Duration() : Duration())) ?? Duration()) < Duration())) {
                var53 = var57;
              } else {
                var101 = (true ? var101 : <bool>{true});
                var62 = UnimplementedError('U\u{1f600}\u2665ZJw');
              }
              var118 ??= (true ? WeakReference<bool>(true) : (false ? var118 : WeakReference<bool>(false)));
            }
            /*
             * Multi-line
             * comment.
             */
            {
              int loc2 = 20;
              while (--loc2 > 0){
                var119 = var119;
              }
            }
          } finally {
            print(<int,int>{
              (36 | (--var75)) : 20,
              (var75++) : (Float32x4.xwyx as int)
            });
          }
          var145 = <int,int>{
            (6442450943 ~/ -74) : var75
          };
        }
      }
      throw Int64List.fromList(<int>[var75, var13[var21[(++var75)]!]!, 41, -46, -17]);
    }    return var109;
  }


}

mixin class X0 {
  MapEntry<bool, double> fld0_0 = MapEntry<bool, double>(true, 0.07811489849513054);
  Map<double, String>? fld0_1 = <double,String>{
    0.1300735864334105 : 'N',
    0.9158058011718956 : 'Orh',
    0.19064794932464046 : 'zGCbp',
    0.9052587590137995 : '@K#\u2665\u2665kT',
    0.9249171388902012 : 'nIlj',
    0.4954158505310865 : 'CbZNWze'
  };
  Map<int, double>? fld0_2 = <int,double>{
    28 : 0.1389370179378443,
    -20 : 0.7347849667491815,
    -63 : 0.55830838427668
  };
  Float32x4 fld0_3 = Float32x4.fromFloat64x2(Float64x2.zero());

  @pragma("vm:always-consider-inlining")
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  Expando<String> foo0_0(MapEntry<double, String>? par1, int par2){
    if (par2 >= 37) {
      return Expando<String>('hD\u2665T');
    }    if (true) {
      {
        int loc0 = 0;
        do {
          print(var52);
          return (var41 ? Expando<String>('Mw') : Expando<String>('&'));
        } while (++loc0 < 23);
      }

    } else {
      var66 = var65;
((StringBuffer(47)).writeCharCode(((Uint64List.bytesPerElement as int) ?? var19[-20]!)));
    }    return Expando<String>('aEViG9');
  }

  MapEntry<int, String> foo0_1(Int32x4List? par1, ByteData? par2, Duration? par3){
    print(ByteData(17));    return ((!((!((var41 ? true : var141[((true ? (Int32x4.ywwx as int) : 10) ^ (DateTime.saturday as int))]!))))) ? var179 : MapEntry<int, String>(26, '(\u{1f600}TAm48'));
  }

  FormatException foo0_2(Set<String> par1){
    if ((bool.fromEnvironment(var131[(var125[var41]! ? false : true)]!))) {
      if ((((0.5582004288256436).isNegative) ? false : (!(var109[-37]!)))) {
        {
          int loc0 = 18;
          while (--loc0 > 0){
            var135 = <double,double>{
              <double,double>{
                (atan(0.37884990944760144) as double) : (-((var95[-38]! % 0.6179980952426876))),
                (-(((((var125[var141[loc0]!]! ? (Int32x4.yyyx as int) : 47)).isEven) ? 0.2581330152513033 : 0.7488495678945045))) : (var44 ?? ((true ? var44 : 0.14710278452334336) ?? 0.20501837434427272)),
                (((0.7076499159964159).isInfinite) ? (var41 ? 0.6802249725535392 : 0.32502743756279684) : (true ? var43 : var43)) : var151['@O\u{1f600}+']!,
                (log10e as double) : (((var25[(Int32x4.zxxx as int)]!).isFinite) ? (atan2(0.027540355323660837, (ln10 as double)) as double) : 0.40161267217230767),
                0.3572659346206244 : (0.804988485628942 + (-(0.22128716114051272)))
              }[var25[var75]!]! : (false ? (((!(false)) ? var25[(var75 >> -50)]! : (0.009605268750984663 % 0.7644552408459172)) - ((!(var133[0.5340937428125829]!)) ? 41 : -25)) : 0.6542885877412686),
              (((RegExp('Nb')).isCaseSensitive) ? (var149['3CU!8f']! ? var43 : (-(var25[var11[(~(var15[loc0]!))]!]!))) : (var43 % (-(var43)))) : ((-((ln10 as double))) * (41 ?? -24)),
              (((true ? ((Float64x2(0.8297453019982598, 0.3396263965296332)).max(var37)) : Float64x2.zero())).y as double) : (((bool.hasEnvironment('NJ')) | false) ? var43 : 0.5759672338783309)
            };
          }
        }
      }
    }    return var71;
  }

@override
  @pragma("vm:never-inline")
  MapEntry<double, String>? call(Set<double> par1, int par2, int par3){
    if (par3 >= 10) {
      return MapEntry<double, String>(0.2745688584880037, '!W\u2665(');
    }    print(var184);
    var56 = (true ? IndexError(33, 11, 'uFf#iD\u{1f600}', '3lVwgba', 19) : var55);    return (((true ? (var149['Bq']! ? false : true) : var42) ?? (var41 ? (!(false)) : ((!(false)) ? (var41 && var141[((~((var75--))) & 4)]!) : ((!((false ^ var41))) ? true : (var41 ^ ((0.3471053195828918).isInfinite)))))) ? MapEntry<double, String>(0.18460138523421155, 'L') : MapEntry<double, String>(0.26729472427232936, ''));
  }

  void run() {
    throw (((<int,String>{
      36 : '5lk1zP',
      13 : '',
      -9007199254740992 : '\u{1f600}Vqb#\u{1f600}f',
      18 : '',
      -71 : ''
    }).isNotEmpty) ? FormatException('HIf', 22, 4) : FormatException('CDej', 23, 16));
  }
}

extension XE0 on X0 {
  Int32x4? foo0_Extension0(ByteData? par1, int par2){
    if (par2 >= 9) {
      return Int32x4.bool(false, true, true, true);
    }    {
      int loc0 = 23;
      while (--loc0 > 0){
        /**
         ** Multi-line
         ** documentation comment.
         */
        try {
          return ((Int32x4(13, 28, 41, 12)).withX((((((Float32x4.xzzx as int)).isOdd) | ((var149[var83]! || true) ? false : var109[-16]!)) ? (Int32x4.yxwy as int) : var5[((--var75) >>> 5)]!)));
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          for (int loc1 = 0;loc1 < 37;loc1++){
            var79 += 0.7900692667980458;
            var187 = MapEntry<String, String>('', '');
          }
          var68 ??= StackOverflowError();
        } finally {
          var125 = (true ? <bool,bool>{
            var41 : var41,
            (!((var41 ^ (var41 ? var125[var141[var9[loc0]!]!]! : var41)))) : ((var87).moveNext()),
            (((RegExp('63\u2665')).isMultiLine) && var149[(((false ? MapEntry<int, String>(0, '&s\u{1f600}') : MapEntry<int, String>(17, '&Do\u2665P'))).toString())]!) : ((var35).flagX),
            false : var41,
            var141[var75]! : (true | var149[((false ? var83 : var83) + (((-35 ?? var7[-30]!)).toString()))]!),
            var125[var41]! : ((RegExp('J9Nq')).isDotAll)
          } : ((false ? ((('nzss\u2665' + 'fg\u{1f600}VNb')).isEmpty) : var41) ? <bool,bool>{
            false : var93[9007199254740991]!,
            var93[(var75 ^ loc0)]! : true
          } : <bool,bool>{
            false : var41
          }));
        }
        /// Single-line documentation comment.
        var149.forEach((loc1, loc2){
          var112 ??= Expando<double>('@Qgrq#2');
          for (int loc3 = 0;loc3 < 39;loc3++){
            var51 = var51;
          }
        });
      }
    }
    switch ((((var89).isNotEmpty) ? (Int32x4.xxyw as int) : 49)){
      case 3892419103: {
        print(((Duration() <= ((!((true ?? var125[(var41 & (var41 ? false : var41))]!))) ? (false ? Duration() : Duration()) : new Duration())) ? <String,double>{
          'Y0DY' : ((true && var41) ? var127[(((false || var41) ? var79 : 2147483647) < (0.5244593309339347 ?? var75))]! : (sqrt1_2 as double)),
          'DE1' : (-(((atan((-(0.3007827139634872))) as double) - 0))),
          var99[var75]! : var43
        } : var151));
        break;
      }
      case 3892419110: {
        // Single-line comment.
        {
          Map<int, bool>? loc0 = <int,bool>{
            ((var133[0.12587910780585054]! ? ((var42 ?? (Duration() <= ((var45 ~/ -91) + Duration()))) ?? var149[((!(var41)) ? var83 : var131[(false ? (('').endsWith('&T#OC')) : var41)]!)]!) : false) ? (-((Int32x4.yxwy as int))) : (Float32x4.zxzz as int)) : (((((((!(var41)) ? var85 : var85)).iterator)).moveNext()) ? true : var125[(var41 ? (!(var109[-68]!)) : false)]!),
            (Float32x4.xwxx as int) : false,
            9007199254740992 : ((false ? 0.3604955247896412 : (0.3451137805392053 ?? var75)) >= ((Duration() >= var45) ? -68 : var79))
          };
          {
            MapEntry<int, int>? loc1 = var178;
            var136 = <double,double>{
              0.3158262036315288 : var43,
              var43 : var143[(var75++)]!,
              (cos(var127[var149[var83]!]!) as double) : var25[(false ? var75 : var75)]!,
              0.36634470765712535 : ((false ? (Duration() >= Duration()) : (var43 >= 0.7390381776357431)) ? 0.5477330721264602 : 0.08881989796697876)
            };
            var182 ??= var182;
          }
          var147.forEach((loc1, loc2){
            var151.forEach((loc3, loc4){
              var73 = IntegerDivisionByZeroException();
            });
          });
        }
        break;
      }
      case 3892419117: {
        var88 ??=         foo0(39);
        break;
      }
    }    return Int32x4.bool(true, true, true, false);
  }

  @pragma("vm:prefer-inline")
  bool foo0_Extension1(){
    for (int loc0 in (Int16List.fromList((var19 + Int8List.fromList(Uint8ClampedList(17)))))){
      var163 = var163;
    }    return true;
  }


}

class X1 with X0 {
  Uint8ClampedList? fld1_0 = Uint8ClampedList.fromList(Uint64List(37));
  Error fld1_1 = new Error();

  @pragma("vm:entry-point")
  bool? foo1_0(StringBuffer? par1){
    var61 = var61;
    print((Uint8ClampedList.fromList((var5 + var17))));    return false;
  }

@pragma('')
  Set<int> foo1_1(){
    switch ((--var75)){
      case 672209516: {
        var12 = Int16List(0);
        break;
      }
      case 672209525: {
        print(MapEntry<double, String>(0.9440121863200153, 'P)ttd7X'));
        break;
      }
      case 672209534: {
        print((var46 ?? (true ? (-(Duration())) : (-(Duration())))));
        break;
      }
    }
    for (int loc0 in var21){
      switch ((-((true ? var75 : (Int32x4.zyzz as int))))){
        case 1162909665: {
          for (int loc1 in Int32List.fromList(Uint8List.fromList(Uint64List.fromList(Int16List.fromList(Uint8List(6)))))){
            /**
             ** Multi-line
             ** documentation comment.
             */
            {
              int loc2 = 44;
              while (--loc2 > 0){
                try {
                  var99 = (var41 ? <String>[(SetBase.setToString(((<int>{(var5[var19[1]!]! ^ (--var75))}).intersection(<int>{loc0})))), 'v\u2665-e', 'K', (var93[-62]! ? 'D\u{1f600}&q' : ((new StateError('\u2665Gz')).toString())), 'a)D', (((false ? (++var75) : loc1)).toRadixString(6442450943))] : <String>[(var41 ? (Uri.decodeFull(var83)) : var147[-41]!)]);
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  /**
                   ** Multi-line
                   ** documentation comment.
                   */
                  var105 = <int>{-2147483648,                   for (int loc3 in <int>{(-((Float32x4.yxzz as int))), 22,                   if (var93[var15[var113[loc1]!]!]!)(~(var13[39]!)),                   if ((true ? (((var109[var153['']!]! ? var147 : <int,String>{
                    6442450945 : 'WG'
                  })).isNotEmpty) : true))(~(-17)), (++var75)})
-1, 43, (false ? (((RegExp('BsrSF')).isUnicode) ? -92 : 2147483649) : (var133[0.5132636372344797]! ? (var75++) : (var125[((((0.9082045309425487 % -2147483649)).isNegative) ^ var141[(var75++)]!)]! ? var129[(!(false))]! : loc1))), (((39).modPow((++var75), (-((Int32x4.zwxx as int)))) as int) << (--var75))};
                  var8 = var7;
                }
                var23 = var23;
              }
            }
          }
          break;
        }
        case 1162909667: {
          var140 = null;
          break;
        }
        case 1162909669: {
          var167 = var167;
          break;
        }
      }
    }    return var105;
  }

  Float32x4List? foo1_2(StackOverflowError par1, int par2){
    if (par2 >= 18) {
      return Float32x4List(46);
    }    throw MapEntry<double, String>(0.8279178653155855, 'J5\u2665h');
  }

@override
  MapEntry<double, String>? call(Set<double> par1, int par2, int par3){
    if (par3 >= 42) {
      return MapEntry<double, String>(0.42772421344022526, ')dLUrv');
    }    var135 = <double,double>{
      var43 : ((-(var79)) / (-((-(30))))),
      (e as double) : (log2e as double),
      (((-((tan(var43) as double))) - (true ? par2 : -23)) - (-(0.4063003259432375))) : 0.2849491020887852,
      (var43 + (10 % var79)) : var151['2N\u{1f600}-Ws']!
    };    return     X1()(<double>{0.8135839401167152, var43, ((-(0.11052244595495442)) / (-(0.976837178975521))), 0.22332174651492287}, (var75--), par3 + 1);
  }

  void run() {
    super.run();
    return;

  }
}

extension XE1 on X1 {
  bool foo1_Extension0(Runes? par1, MapEntry<String, int>? par2, WeakReference<double>? par3){
    switch ((Duration.minutesPerDay as int)){
      case 3221522265: {
((StringBuffer(14)).clear());
        break;
      }
      case 3221522273: {
        var88 ??= ((Runes('K\u{1f600}S\u{1f600}x')).iterator);
        break;
      }
      case 3221522281: {
        if (var41) {
          switch (-40){
            case 728904771: {
              var35 &= new Int32x4(49, 46, 28, 8);
              break;
            }
            case 728904776: {
              if (((<int>{(~(var19[var137[0.5751116583422313]!]!))}).add((((0.891656627192484 - (false ? (true ? var79 : var75) : 0.7105911203498928))).toInt() as int)))) {
                var156 = <String,String>{
                  'WDR' : var147[(-((((var81).isUnicode) ? (var41 ? -78 : var13[var75]!) : -31)))]!,
                  'v\u2665wuJs' : var83,
                  ((((((var41 ? var43 : 0.8298276594690334) / (var79 % var75))).toStringAsPrecision(var75))).toUpperCase()) : 'T-',
                  var83 : var139[var43]!,
                  var147[((~(var21[var13[var129[false]!]!]!)) >> 0)]! : var115[var75]!,
                  var139[var95[-4]!]! : ((((true ? var41 : false) ? '\u2665zK\u2665k' : var84) ?? var83) ?? var83)
                };
              }
              break;
            }
            default: {
              var23 = ((((!(var141[(var75 & var15[-61]!)]!)) ? true : (((!(false)) ? Duration() : Duration()) > var45)) ? ((true ?? false) ? ((StringBuffer(40)).isNotEmpty) : ((<int,String>{
                -54 : ((((tan((var141[-1]! ? 0.3343023782057919 : var43)) as double) ?? 0.14854519041460235)).toStringAsExponential((-44 ?? (false ? 19 : var76))))
              }).isNotEmpty)) : (true ? var41 : (var41 ? true : false))) ? Float32List.fromList(Float64List(19)) : var23);
              break;
            }
          }
        }
        break;
      }
    }    return ((!(false)) ? ((((var29[21]!).withFlagY((!(false))))).flagX) : var41);
  }

  @pragma("vm:entry-point")
  Uint64List foo1_Extension1(String? par1, Int32x4List? par2, MapEntry<bool, bool>? par3, int par4){
    if (par4 >= 38) {
      return Uint64List.fromList(Uint32List.fromList(Int32List(3)));
    }    {
      MapEntry<bool, int> loc0 = MapEntry<bool, int>(false, 6);
      throw var125;
    }
    var59 = var73;    return     foo1_Extension1(((var85).string), null, (var41 ? (false ? MapEntry<bool, bool>(false, true) : MapEntry<bool, bool>(true, true)) : MapEntry<bool, bool>(true, false)), par4 + 1);
  }


}

main() {
  try {
    foo0((~(var153[var83]!)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1(<int,bool>{
      6442450943 : true,
      -28 : false
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    foo2(var11, TypeError(), ((!(var41)) ? ArgumentError.value(22, '\u2665', 30) : (true ? RangeError.index(2, 17, 'EPq2P', '', 34) : var53)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo2() throws');
  }
  try {
    foo3(MapEntry<String, double>('t', 0.028591677148802508), (var125[var125[(var133[0.3674874910853527]! ? true : var41)]!]! ? null : MapEntry<double, String>(0.6611663138013115, 'UV7B\u{1f600}E+')), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo3() throws');
  }
  try {
    var105.foo0_Extension0(MapEntry<bool, double>(false, 0.6840802574379533), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var105.foo0_Extension0() throws');
  }
  try {
    var39.foo1_Extension0((false ? UnsupportedError('zsAPK') : IntegerDivisionByZeroException()), FormatException('', 37, 3));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var39.foo1_Extension0() throws');
  }
  try {
    fooE1(var39).foo1_Extension1(Float64x2List(32), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE1(var39).foo1_Extension1() throws');
  }
  try {
    var39.foo1_Extension2();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var39.foo1_Extension2() throws');
  }
  try {
    (var119).foo2_Extension0((Endian.big), Duration());
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var119).foo2_Extension0() throws');
  }
  try {
    fooE3(var51).foo3_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE3(var51).foo3_Extension0() throws');
  }
  try {
    var51.foo3_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var51.foo3_Extension1() throws');
  }
  try {
    var51.foo3_Extension2(<int,double>{
      15 : 0.1956682210871813,
      -19 : 0.6738236219293333,
      4294967296 : 0.013037683569941949
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var51.foo3_Extension2() throws');
  }
  try {
    (var75).foo4_Extension0(var81, var182);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var75).foo4_Extension0() throws');
  }

  try {
    X0().foo0_0(var172, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0().foo0_1(var30, ByteData(16), (false ? var46 : Duration()));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_1 throws');
  }
  try {
    X0().foo0_2(<String>{'4VU8J', 'gpE', 'q'});
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_2 throws');
  }
  try {
    X0()(<double>{0.9097891801188032, 0.2854663013560368, 0.9622372320424685, 0.6383593905156992}, (--var75), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    XE0(X0()).foo0_Extension0(((!((!(var41)))) ? ByteData(38) : var4), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE0(X0()).foo0_Extension0 throws');
  }
  try {
    XE0(X0()).foo0_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE0(X0()).foo0_Extension1 throws');
  }
  try {
    X1().foo1_0(var90);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_0 throws');
  }
  try {
    X1().foo1_1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_1 throws');
  }
  try {
    X1().foo1_2(StackOverflowError(), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_2 throws');
  }
  try {
    X1()(<double>{0.2560661419438609, 0.25069126026314237, 0.44312171397154465}, var129[true]!, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    X1().foo1_Extension0(Runes('v-F#i'), MapEntry<String, int>('Jo!6qw', 22), WeakReference<double>(0.9545094175904817));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension0 throws');
  }
  try {
    XE1(X1()).foo1_Extension1('', (var41 ? var30 : Int32x4List(6)), var158, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE1(X1()).foo1_Extension1 throws');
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