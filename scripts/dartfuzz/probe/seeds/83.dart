// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 83 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
StackOverflowError var0 = StackOverflowError();
Map<String, String> var1 = <String,String>{
  '' : '',
  '&G' : 'woj',
  'u' : '#',
  '\u{1f600}' : 's'
};
Endian var2 = (Endian.host);
Endian? var3 = (Endian.big);
ByteData var4 = ByteData(2);
ByteData? var5 = ByteData(47);
Int8List var6 = Int8List.fromList(Uint32List.fromList(Uint32List.fromList(Int64List.fromList(Uint8List.fromList(Int16List.fromList(Uint32List(35)))))));
Int8List? var7 = Int8List.fromList(Int32List(12));
Uint8List var8 = Uint8List.fromList(Uint32List(47));
Uint8List? var9 = Uint8List.fromList(Uint64List.fromList(<int>[5, -84]));
Uint8ClampedList var10 = Uint8ClampedList.fromList(Int8List.fromList(Uint8List.fromList(Int32List.fromList(new Int16List(34)))));
Uint8ClampedList? var11 = Uint8ClampedList.fromList(Uint16List(25));
Int16List var12 = Int16List.fromList(Uint8ClampedList.fromList(Int64List.fromList(Uint8List(4))));
Int16List? var13 = Int16List.fromList(Uint32List.fromList(Uint8List(8)));
Uint16List var14 = Uint16List.fromList(Uint8List(39));
Uint16List? var15 = Uint16List(16);
Int32List var16 = Int32List.fromList(Uint8List(30));
Int32List? var17 = Int32List.fromList(Uint32List.fromList(Int64List.fromList(<int>[20])));
Uint32List var18 = Uint32List(49);
Uint32List? var19 = Uint32List(19);
Int64List var20 = Int64List.fromList(new Int16List(8));
Int64List? var21 = Int64List(49);
Uint64List var22 = Uint64List(1);
Uint64List? var23 = Uint64List(27);
Float32List var24 = Float32List.fromList(Float32List.fromList(<double>[0.261392280858052, 0.948606379519729, 0.8997160111407387]));
Float32List? var25 = Float32List(23);
Float64List var26 = Float64List.fromList(Float32List.fromList(<double>[0.5513747925925873, 0.28206357645886737, 0.2930209956954415, 0.054846667277374084]));
Float64List? var27 = Float64List(1);
Float32x4List var28 = Float32x4List(18);
Float32x4List? var29 = Float32x4List(46);
Int32x4List var30 = Int32x4List(49);
Int32x4List? var31 = Int32x4List(33);
Float64x2List var32 = Float64x2List(43);
Float64x2List? var33 = Float64x2List(43);
Float32x4 var34 = Float32x4.fromFloat64x2(Float64x2.splat(0.8853780666645927));
Float32x4? var35 = Float32x4.splat(0.4567959461510095);
Int32x4 var36 = Int32x4(2, 42, 36, 6);
Int32x4? var37 = Int32x4(15, 17, 18, 45);
Float64x2 var38 = Float64x2(0.9822078418341978, 0.5981954539885225);
Float64x2? var39 = Float64x2.splat(0.3429601104100932);
Deprecated var40 = Deprecated('8D2');
Deprecated? var41 = Deprecated('vTL');
bool var42 = true;
bool? var43 = null;
double var44 = 0.19376844142027183;
double? var45 = 0.07393973366120055;
Duration var46 = Duration();
Duration? var47 = Duration();
Error var48 = Error();
Error? var49 = Error();
AssertionError var50 = AssertionError(45);
AssertionError? var51 = AssertionError(4);
TypeError var52 = new TypeError();
TypeError? var53 = TypeError();
ArgumentError var54 = ArgumentError.value(24, 'Vu3@45', 4);
ArgumentError? var55 = ArgumentError(35, 'Pz(i');
RangeError var56 = RangeError.range(0.8844105322858501, 1, 5, 'p', 'E');
RangeError? var57 = RangeError(2);
IndexError var58 = IndexError(39, 21, 'Vpa\u2665#', '!dh', 31);
IndexError? var59 = IndexError(49, 38, 'eJ', 'NNQFN&l', 32);
UnsupportedError var60 = UnsupportedError('\u{1f600}tidV');
UnsupportedError? var61 = UnsupportedError('Hn\u{1f600}kIV');
UnimplementedError var62 = UnimplementedError('(kf');
UnimplementedError? var63 = UnimplementedError('\u{1f600}-XLxJ');
StateError var64 = StateError('\u{1f600}SxvFr');
StateError? var65 = new StateError('qo5');
ConcurrentModificationError var66 = ConcurrentModificationError(29);
ConcurrentModificationError? var67 = ConcurrentModificationError(28);
StackOverflowError var68 = StackOverflowError();
StackOverflowError? var69 = StackOverflowError();
Exception var70 = Exception(23);
Exception? var71 = new Exception(20);
FormatException var72 = FormatException('J', 27, 26);
FormatException? var73 = FormatException('ga+)KY', 10, 30);
IntegerDivisionByZeroException var74 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var75 = IntegerDivisionByZeroException();
int var76 = -2147483648;
int? var77 = 12;
Null var78 = null;
Null? var79 = null;
num var80 = -24;
num? var81 = -77;
RegExp var82 = RegExp('t3\u2665-9');
RegExp? var83 = RegExp('');
String var84 = '38n@b!(';
String? var85 = 'EKs';
Runes var86 = Runes('\u2665TTf\u2665x');
Runes? var87 = Runes('\u26656GEpA');
RuneIterator var88 = RuneIterator.at('nXOZr\u2665', 38);
RuneIterator? var89 = RuneIterator.at('-fJ', 45);
StringBuffer var90 = StringBuffer(7);
StringBuffer? var91 = StringBuffer(35);
Symbol var92 = Symbol('');
Symbol? var93 = Symbol('VJo');
List<bool> var94 = <bool>[false, true, false];
List<bool>? var95 = <bool>[true, true, true, false, false, false];
List<double> var96 = <double>[0.21389542658378613, 0.23439193241452816, 0.6456180867385961];
List<double>? var97 = <double>[0.06677501682223674, 0.7566857831368932, 0.1409749716278268, 0.20352267400572177, 0.5880190233248441, 0.22028572053889584];
List<int> var98 = new Uint8ClampedList(38);
List<int>? var99 = Int16List(6);
List<String> var100 = <String>['1&#', '7eO9w+\u2665', 'T!fY0g'];
List<String>? var101 = <String>['28Z9EO', '@D', ''];
Set<bool> var102 = <bool>{true, true};
Set<bool>? var103 = <bool>{true, true, false, false, true, false};
Set<double> var104 = <double>{0.002499752733730598, 0.8889751161498748, 0.37634201646956156, 0.059922528106031825, 0.6607121161866237, 0.7310596188848495};
Set<double>? var105 = null;
Set<int> var106 = <int>{-0, ...<int>{37, -67, -93}};
Set<int>? var107 = <int>{-92, 8589934591};
Set<String> var108 = <String>{'ceNp8k'};
Set<String>? var109 = null;
Expando<bool> var110 = Expando<bool>('U3N#');
Expando<bool>? var111 = Expando<bool>('BAYI');
Expando<double> var112 = Expando<double>('');
Expando<double>? var113 = Expando<double>('\u{1f600}ac5L');
Expando<int> var114 = Expando<int>('');
Expando<int>? var115 = Expando<int>('\u2665\u2665\u{1f600}5');
Expando<String> var116 = Expando<String>('SVDV');
Expando<String>? var117 = Expando<String>('E8Nb');
WeakReference<bool> var118 = WeakReference<bool>(true);
WeakReference<bool>? var119 = WeakReference<bool>(true);
WeakReference<double> var120 = WeakReference<double>(0.42075348725177064);
WeakReference<double>? var121 = WeakReference<double>(0.6130315711962295);
WeakReference<int> var122 = WeakReference<int>(47);
WeakReference<int>? var123 = WeakReference<int>(47);
WeakReference<String> var124 = WeakReference<String>('\u2665uG\u{1f600}');
WeakReference<String>? var125 = WeakReference<String>('pqYl#');
Map<bool, bool> var126 = <bool,bool>{
  false : true,
  false : false
};
Map<bool, bool>? var127 = <bool,bool>{
  true : true,
  false : true,
  true : true,
  true : false,
  true : true
};
Map<bool, double> var128 = <bool,double>{
  false : 0.7075492683066331,
  false : 0.7763758792514704
};
Map<bool, double>? var129 = <bool,double>{
  false : 0.26837408276809205
};
Map<bool, int> var130 = <bool,int>{
  true : 17,
  true : 43,
  false : 25,
  true : 30,
  true : -29,
  true : -12
};
Map<bool, int>? var131 = <bool,int>{
  true : -56,
  false : -21
};
Map<bool, String> var132 = <bool,String>{
  false : 'C(Z1',
  false : '\u2665@'
};
Map<bool, String>? var133 = <bool,String>{
  false : '',
  false : '-Br',
  true : '@nLs',
  false : '9XRcIhb'
};
Map<double, bool> var134 = <double,bool>{
  0.31699731127004815 : false,
  0.16897287627879676 : false,
  0.8302903401377265 : true,
  0.6410708328941407 : true,
  0.09794399793538044 : true
};
Map<double, bool>? var135 = <double,bool>{
  0.051755973706994474 : true,
  0.4732757005668171 : false,
  0.8277863220264687 : false,
  0.1434692318965527 : false,
  0.16649149659408802 : true
};
Map<double, double> var136 = <double,double>{
  0.6443665739326288 : 0.6585117982717937
};
Map<double, double>? var137 = <double,double>{
  0.9472210184144938 : 0.5591401228828417,
  0.17544087159663924 : 0.6798413889968906
};
Map<double, int> var138 = <double,int>{
  0.0046351247783096294 : 34,
  0.8972290521530751 : 2147483649,
  0.09687764629591233 : 12
};
Map<double, int>? var139 = <double,int>{
  0.3096310781274866 : 34,
  0.6830181164884148 : 22,
  0.9870113212314947 : -79
};
Map<double, String> var140 = <double,String>{
  0.19145885083218506 : 'kz\u2665#db'
};
Map<double, String>? var141 = <double,String>{
  0.850388865879469 : 'xia',
  0.8414271118315387 : 't',
  0.8102890072084158 : ''
};
Map<int, bool> var142 = <int,bool>{
  -5 : true,
  -49 : true,
  -77 : true,
  13 : false,
  6 : true,
  -54 : true
};
Map<int, bool>? var143 = <int,bool>{
  43 : true,
  41 : false,
  -76 : false,
  3 : true
};
Map<int, double> var144 = <int,double>{
  16 : 0.7712869443022392,
  4294967297 : 0.6285302525295161,
  35 : 0.048764819582197916,
  -31 : 0.9582210909629446,
  3 : 0.43838013933649767
};
Map<int, double>? var145 = <int,double>{
  -59 : 0.6001520712352195
};
Map<int, int> var146 = <int,int>{
  1 : 37,
  -90 : -69
};
Map<int, int>? var147 = <int,int>{
  14 : 38
};
Map<int, String> var148 = <int,String>{
  for (int loc0 in <int>{6, 16})
  0 : '8',
  49 : '',
  -78 : 'TcbGv8'
};
Map<int, String>? var149 = <int,String>{
  21 : '',
  48 : ' XZ)\u{1f600}'
};
Map<String, bool> var150 = <String,bool>{
  '8lP @\u2665U' : false,
  'LV' : true
};
Map<String, bool>? var151 = <String,bool>{
  'xbGM' : true,
  '\u2665' : false,
  'kfI' : true,
  'VNi#u' : true,
  'J6UE' : false,
  '\u{1f600}' : false
};
Map<String, double> var152 = <String,double>{
  '3@T30D' : 0.30344253340675154,
  'fP\u2665W\u26659D' : 0.6774260386748799,
  'Q' : 0.10265544962023299,
  'GB( ' : 0.3051962214167525,
  'Up' : 0.21969391371622593
};
Map<String, double>? var153 = <String,double>{
  '\u2665l83xgs' : 0.8649848997582132,
  'G' : 0.4099404240201774,
  'Y' : 0.2791441335320386,
  'W92' : 0.4400452585964454
};
Map<String, int> var154 = <String,int>{
  'wB@pAja' : 27,
  'L' : 33
};
Map<String, int>? var155 = null;
Map<String, String> var156 = <String,String>{
  '\u26650\u{1f600}7!' : 'VXK\u{1f600}U4',
  'l\u2665HUr' : '!I',
  'XVOJj' : '',
  ' HY' : 'C1UsO\u{1f600}',
  'Sz\u26657Gy\u{1f600}' : ''
};
Map<String, String>? var157 = <String,String>{
  'n!3zC' : 'TQZ',
  '(' : 'b',
  '\u2665' : 'oFh\u{1f600}sVn'
};
MapEntry<bool, bool> var158 = MapEntry<bool, bool>(true, false);
MapEntry<bool, bool>? var159 = MapEntry<bool, bool>(false, true);
MapEntry<bool, double> var160 = MapEntry<bool, double>(true, 0.558342041607281);
MapEntry<bool, double>? var161 = MapEntry<bool, double>(false, 0.6798202606246944);
MapEntry<bool, int> var162 = MapEntry<bool, int>(false, 5);
MapEntry<bool, int>? var163 = MapEntry<bool, int>(false, 10);
MapEntry<bool, String> var164 = MapEntry<bool, String>(false, 'wN7pg60');
MapEntry<bool, String>? var165 = MapEntry<bool, String>(true, '7eIYD(');
MapEntry<double, bool> var166 = MapEntry<double, bool>(0.18662658751401762, true);
MapEntry<double, bool>? var167 = MapEntry<double, bool>(0.9448517162441552, false);
MapEntry<double, double> var168 = MapEntry<double, double>(0.02766622090315607, 0.4665454254518916);
MapEntry<double, double>? var169 = MapEntry<double, double>(0.7026965211862407, 0.37939308294991914);
MapEntry<double, int> var170 = new MapEntry<double, int>(0.6183256971595809, 34);
MapEntry<double, int>? var171 = MapEntry<double, int>(0.9561462228003795, 40);
MapEntry<double, String> var172 = MapEntry<double, String>(0.9999786563907492, 'i');
MapEntry<double, String>? var173 = MapEntry<double, String>(0.8177077954792988, 'dq8OrXC');
MapEntry<int, bool> var174 = new MapEntry<int, bool>(0, true);
MapEntry<int, bool>? var175 = MapEntry<int, bool>(12, true);
MapEntry<int, double> var176 = MapEntry<int, double>(16, 0.9588495673864464);
MapEntry<int, double>? var177 = MapEntry<int, double>(1, 0.3321596550146829);
MapEntry<int, int> var178 = MapEntry<int, int>(1, 38);
MapEntry<int, int>? var179 = MapEntry<int, int>(31, 21);
MapEntry<int, String> var180 = MapEntry<int, String>(22, '');
MapEntry<int, String>? var181 = MapEntry<int, String>(22, 'rAr');
MapEntry<String, bool> var182 = MapEntry<String, bool>('gsn3!fC', true);
MapEntry<String, bool>? var183 = MapEntry<String, bool>('-N)Q', true);
MapEntry<String, double> var184 = MapEntry<String, double>('', 0.9717932970204223);
MapEntry<String, double>? var185 = MapEntry<String, double>('Uz', 0.45441188215100803);
MapEntry<String, int> var186 = new MapEntry<String, int>('h', 3);
MapEntry<String, int>? var187 = MapEntry<String, int>('HeHW', 13);
MapEntry<String, String> var188 = MapEntry<String, String>('u6E-S', 'bH');
MapEntry<String, String>? var189 = MapEntry<String, String>('\u2665TN', 'l2pH');

@pragma("vm:always-consider-inlining")
bool? foo0(List<int> par1, Map<bool, String>? par2, ByteData par3, int par4){
  if (par4 >= 46) {
    return true;
  }  var138.forEach((loc0, loc1){
    /**
     ** Multi-line
     ** documentation comment.
     */
    if (((StringBuffer(48)).isEmpty)) {
      for (double loc2 in var26){
        var103 = <bool>{true, false, false, true, false, true, false};
        return;

      }
      // Single-line comment.
      print(var138);
    }
    switch ((Float32x4.zzzz as int)){
      case 2330095107: {
        var144 = <int,double>{
          -9 : 0.49191512330474885,
          40 : 0.7370359511159955,
          0 : 0.5710583300797182,
          -42 : 0.4050529008764052,
          -54 : 0.3331663885445617,
          -78 : 0.5005014803751434
        };
        break;
      }
      case 2330095113: {
        var146.forEach((loc2, loc3){
          var11 = Uint8ClampedList(41);
          var27 = ((var26).sublist((-(var18[(Int32x4.zywx as int)]!)), var77));
        });
        break;
      }
      default: {
((RuneIterator('+!')).reset((++var76)));
        break;
      }
    }
  });
  {
    WeakReference<double> loc0 = WeakReference<double>(0.6118438769887732);
    return (((var46 * var80) < (-(Duration()))) ? (((var43 ?? var42) ?? var94[(4294967296 & 15)]!) ?? (((var42 ? (!((true ? false : true))) : false) ? (false ?? true) : false) ?? ((var43 ?? true) ?? var42))) : var43);
  }  return false;
}

MapEntry<int, bool> foo1(MapEntry<int, bool> par1, int par2){
  if (par2 >= 48) {
    return MapEntry<int, bool>(9, false);
  }  if (var126[((new RegExp('E\u2665LC')).isMultiLine)]!) {
    /*
     * Multi-line
     * comment.
     */
    var40 = (((-(var46)) >= var46) ? var40 : Deprecated(''));
    var7 = Int8List.fromList(Int16List.fromList(Uint32List.fromList(Int8List.fromList(new Uint16List(38)))));
  } else {
    print(UnimplementedError(''));
  }
  if (var42) {
    var33 = Float64x2List(13);
    var140.forEach((loc0, loc1){
      /// Single-line documentation comment.
      switch (var76){
        case 1578245274: {
          {
            int loc2 = 0;
            do {
              var54 = IndexError.withLength(23, 12);
(((true ? var18 : Int64List.fromList(Uint8ClampedList.fromList(Int8List.fromList(Int32List(22)))))).add((Float32x4.xxzw as int)));
            } while (++loc2 < 49);
          }

          break;
        }
        case 1578245275: {
          var72 = FormatException('zs', 32, 7);
          break;
        }
        default: {
          print(var124);
          break;
        }
      }
      var155 = <String,int>{
        '+\u{1f600}Fz' : 1,
        '\u{1f600}acbF0H' : 37,
        '9rO9F!' : 5,
        'OXj)HJD' : -88,
        '7' : 26
      };
    });
  } else {
    var142.forEach((loc0, loc1){
      try {
        {
          Map<bool, double> loc2 = <bool,double>{
            false : 0.41913709271246724,
            false : 0.5886467390589919
          };
          try {
            /// Single-line documentation comment.
((<int>{42}).clear());
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            var48 = AssertionError(0);
          } finally {
            var97 = var26;
            var77 = (17 ~/ var44);
          }
          var28 = Float32x4List(23);
        }
        for (int loc2 = 0;loc2 < 27;loc2++){
          var132.forEach((loc3, loc4){
            var181 ??= MapEntry<int, String>(39, 'Y');
          });
        }
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        var147 = <int,int>{
          8589934591 : 0,
          -81 : 30,
          28 : -44,
          9007199254740991 : 17
        };
      }
    });
  }  return   foo1(((false ? var126[(!(var42))]! : var110[(-((~((~(var76))))))]!) ? (true ? MapEntry<int, bool>(32, true) : par1) : MapEntry<int, bool>(22, false)), par2 + 1);
}

@pragma('qfPW20o')
Int16List? foo2(ByteData? par1, Float32x4 par2, int par3){
  if (par3 >= 33) {
    return Int16List(6);
  }  return Int16List(49);
}

@pragma('SQEo2')
Expando<double> foo3(MapEntry<bool, double>? par1, StackOverflowError? par2){
  print(((bool.hasEnvironment(((var110[(var76--)]! ? var85 : 'prb') ?? 'ZyzN3X'))) ? RuneIterator('ltmMP') : (((var42 ? Runes('dG') : Runes('ey7#GZO'))).iterator)));
  var164 = MapEntry<bool, String>(false, 'ahic');  return Expando<double>('(jG\u2665');
}

extension fooE0 on UnimplementedError {
  @pragma("vm:always-consider-inlining")
  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  Float32x4List foo0_Extension0(Map<double, int>? par1, MapEntry<bool, bool> par2, Expando<int>? par3, int par4){
    if (par4 >= 2) {
      return (((-32).isEven) ? Float32x4List(0) : var28);
    }    for (int loc0 in Int8List(34)){
      {
        int loc1 = 17;
        while (--loc1 > 0){
          {
            int loc2 = 5;
            while (--loc2 > 0){
              var32 = Float64x2List(7);
            }
          }
        }
      }
      /// Single-line documentation comment.
      for (int loc1 = 0;loc1 < 45;loc1++){
        // Single-line comment.
        print((((((var148[(-((--var76)))]!).replaceRange((-((++loc0))), -98, ((UnsupportedError('sE')).toString())))).isNotEmpty) ? (-((-(0.119280607942158)))) : 0.45323520685774266));
        var25 = Float32List(33);
      }
    }
    for (int loc0 = 0;loc0 < 17;loc0++){
      print(MapEntry<bool, double>(false, 0.1360161994318385));
    }    return ((var28).sublist((var76--), -14));
  }

  Map<String, bool> foo0_Extension1(Int8List par1, int par2){
    if (par2 >= 26) {
      return <String,bool>{
        var156[var148[(-51 >> -94)]!]! : var42,
        (('pHE0').trimLeft()) : var42,
        (var42 ? 'nuX' : var148[var154[((var90).toString())]!]!) : var42,
        ((var100[var76]!).trimRight()) : (var42 ? var42 : (var84 == <bool,double>{
          (((var88).moveNext()) ? false : false) : (((var136[var144[-95]!]!).sign as double) ?? 0.03751716083573864)
        })),
        var84 : true
      };
    }    print(<int,double>{
      17 : ((0.5582021366438541).sign as double)
    });
    var36 &= ((var110[(var154[var100[(var76++)]!]! >> -55)]! ? false : var110[(Float32x4.zxyx as int)]!) ? Int32x4.fromFloat32x4Bits(Float32x4.zero()) : (Int32x4.fromFloat32x4Bits(((var34).scale(var44)))));    return <String,bool>{
      ((FormatException('woOx6\u{1f600}j', 31, 32)).toString()) : var42,
      ('d0)\u{1f600}uO' * 14) : (((false ? var148 : (Map<int, String>.identity()))).isEmpty),
      var84 : var42,
      (null ?? 'dA') : true,
      (var148[(var76 >>> (Int32x4.yzwz as int))]! * 4) : var42,
      'R7PRi' : (var42 ? (var80 > 0.7838192121062851) : (true ? (!(var142[-2147483648]!)) : (var134[(false ? var44 : var24[var10[var76]!]!)]! ? ((var82).isCaseSensitive) : true)))
    };
  }

  bool? foo0_Extension2(IndexError? par1){
    if (var42) {
      var86 = ((((-(var80)) < 0.05849008858027849) ? true : (!((var42 ? var42 : false)))) ? ((((('o').replaceRange((-(-92)), (Int32x4.wyww as int), var84)) ?? ((var85 ?? var85) ?? (false ? ((IntegerDivisionByZeroException()).toString()) : (Uri.decodeFull(var84)))))).runes) : Runes('iHU&O4'));
    }
    return ((var94[(var76--)]! ? (((!(false)) ? var46 : Duration()) <= Duration()) : (var42 || true)) ? true :     foo0((List<int>.empty()), var133, var4, 0));
  }


}

extension fooE1 on Map<int, bool> {
  @pragma("vm:prefer-inline")
  Map<String, double> foo1_Extension0(MapEntry<String, String> par1, Expando<bool>? par2){
    print(var41);
    if (var142[var76]!) {
      // Single-line comment.
      var134.forEach((loc0, loc1){
        /// Single-line documentation comment.
        var30[(-((-((Int32x4.xyzw as int)))))] = var36;
      });
      /// Single-line documentation comment.
      return var152;
    } else {
      var180 = var180;
    }    return var152;
  }


}

extension fooE2 on Uint16List {
  MapEntry<int, int>? foo2_Extension0(Map<String, double> par1){
    throw (((var76).isEven) ? IndexError(13, 3, 'jWMc', 'm1pA#rA', 17) : IndexError(18, 6, ' I\u{1f600}\u{1f600}FGG', ')', 47));
  }

  Expando<double> foo2_Extension1(MapEntry<double, int>? par1, List<int> par2, int par3){
    if (par3 >= 44) {
      return var112;
    }    var168 = var168;
    for (double loc0 in var24){
      /*
       * Multi-line
       * comment.
       */
      throw       (var14).foo2_Extension1(var171, par2, par3 + 1);
    }    return new Expando<double>('&dijr');
  }

  @pragma("vm:never-inline")
  Set<double>? foo2_Extension2(Map<double, int> par1, Null par2, int par3){
    if (par3 >= 32) {
      return <double>{(((sin(var44) as double)).clamp(0.8348823456485138, (double.negativeInfinity as double)) as double), (log(((!(var42)) ? var24[4]! : (-(0.4343011079062763)))) as double), 0.4724961750395307, 0.14759773356322403, 0.8925443631522813};
    }    switch ((true ? var76 : (-(((-(var44)) ~/ (0.3939834702478381 % var80)))))){
      case 3406889343: {
        switch ((Float32x4.yxwz as int)){
          case 3800349930: {
((var8).removeRange((var42 ? (27 | 20) : var114[-52]!), (Float32x4.yyxw as int)));
            break;
          }
          case 3800349937: {
            /**
             ** Multi-line
             ** documentation comment.
             */
            throw true;
            break;
          }
          default: {
            try {
              for (Int32x4 loc0 in var30){
                {
                  MapEntry<String, String>? loc1 = MapEntry<String, String>('gh2', 'MM');
                  var131 = var130;
(((Uint32List(1) + var18)).insert(var76, 22));
                }
              }
              var137 = <double,double>{
                var152[var132[var42]!]! : (true ? ((!(true)) ? (tan(var44) as double) : 0.48268726115397953) : (-(var44)))
              };
            } on OutOfMemoryError {
              oom();
            } on StackOverflowError {
              oom();
            } catch (exception, stackTrace) {
              var108 = <String>{((((((var30[var146[(var20[var22[31]!]! << var114[(Float32x4.zwzz as int)]!)]!]!).flagW) ? ArgumentError.notNull('n') : var54)).toString()) ?? (var84 * 5)), (var42 ? ((RangeError.value(0.638522034420023, '\u{1f600}PlFH', 'R49')).toString()) : '\u{1f600}DUnl#'), (base64UrlEncode(var98)), (var110[var6[(true ? (31 >>> 25) : -19)]!]! ? ((var110[((('gKgj').isEmpty) ? var76 : -27)]! ? 'YN' : var116[var20[2147483647]!]!) * 43) : (var84 * 10)), ((!(var42)) ? ((var0).toString()) : '@jr2U'), var156['fsgJem']!, var84};
              var119 = WeakReference<bool>(true);
            }
            break;
          }
        }
        break;
      }
      case 3406889352: {
        print(Uint64List.fromList(Int16List.fromList(Uint32List(48))));
        break;
      }
      case 3406889361: {
        switch (((!(var94[(Int32x4.xwxx as int)]!)) ? -62 : (Duration.microsecondsPerSecond as int))){
          case 981640959: {
            var126.forEach((loc0, loc1){
              var183 = MapEntry<String, bool>('pvO\u26653x', true);
              /// Single-line documentation comment.
              var49 = (false ? Error() : AssertionError(17));
            });
            break;
          }
          case 981640961: {
            var48 = StackOverflowError();
            break;
          }
          default: {
            switch ((-(var76))){
              case 1076868853: {
                if (var142[(var76--)]!) {
                  var136.forEach((loc0, loc1){
                    switch ((Int32x4.yxwz as int)){
                      case 3047284713: {
                        var134 = <double,bool>{
                          0.2741053224674407 : true,
                          0.10160617519951531 : true
                        };
                        break;
                      }
                      case 3047284723: {
                        var127 = var127;
                        break;
                      }
                      case 3047284733: {
                        if ((0.004731369284812992 >= ((((var116[(var42 ? 3 : var8[var8[(false ? var130[var42]! : var76)]!]!)]!).isNotEmpty) | true) ? (-(var80)) : 0.4592680235785568))) {
                          var153 = var152;
                        }
                        break;
                      }
                    }
                    var70 = Exception(3);
                  });
                  var183 ??= (true ? var182 : MapEntry<String, bool>('F', false));
                } else {
                  var157 = (true ? (var150[var140[(-(0.24468704099178462))]!]! ? <String,String>{
                    ((var68).toString()) : var84,
                    '\u2665RH\u2665K' : (')YnBW' * 36),
                    var84 : 'qH',
                    var132[false]! : 'x\u{1f600}Mcb',
                    var84 : var100[(~((var76 << var154[((var64).message)]!)))]!
                  } : <String,String>{
                    var132[(!((!(var42))))]! : var84,
                    var140[var44]! : 'm'
                  }) : var156);
                }
                break;
              }
              case 1076868858: {
                {
                  MapEntry<double, bool>? loc0 = null;
                  var118 = WeakReference<bool>(true);
                }
                break;
              }
              default: {
                var157 = <String,String>{
                  ((!(((0.8693411652894466).isInfinite))) ? (var150[var84]! ? ((((!(var94[var20[var138[(var44 / -95)]!]!]!)) ? RuneIterator.at('\u{1f600}C6!8', 24) : var88)).currentAsString) : 'z') : var148[var146[(--var76)]!]!) : (false ? (var42 ? '8)ZoT5' : '') : '7IDP#ot'),
                  var1[(true ? ((StringBuffer(49)).toString()) : var84)]! : var84,
                  '!!' : ((false ? ((false).toString()) : (false ? ((0.3484109247575794).toStringAsFixed((-(-31)))) : ((var42 & var42) ? 'M52F(6' : ''))) + (true ? ((new StateError('n')).toString()) : 'Ugvp\u{1f600}')),
                  var148[var14[var76]!]! : var1['z']!,
                  var84 : var84
                };
                break;
              }
            }
            break;
          }
        }
        break;
      }
    }
    return <double>{(var44 / (null ?? var76)), (-((((-(0.060297510172085955))).ceilToDouble() as double))), (((Int32x4.fromFloat32x4Bits(Float32x4(0.10301581001087667, 0.8035604348571491, 0.31155713849072186, 0.030923399680216956))).flagY) ? (((((!(true)) ? var42 : false) ? var12[18]! : (var76--))).ceilToDouble() as double) : (var126[(!((!(false))))]! ? var26[var20[43]!]! : var44)), (var44 / (0.7248004436670769 + (-(var44)))), ((!((var42 ? var42 : true))) ? var128[var94[((!(var150['kw\u{1f600}']!)) ? (-((Float32x4.yyww as int))) : (Int32x4.zyxx as int))]!]! : (double.infinity as double)), (var80 / (var80 % var80)), var128[false]!};
  }


}

extension fooE3 on MapEntry<String, double> {
  @pragma("vm:prefer-inline")
  TypeError? foo3_Extension0(Map<int, int>? par1, Map<String, int> par2, Map<String, bool> par3, int par4){
    if (par4 >= 49) {
      return (false ? new TypeError() : var53);
    }    /// Single-line documentation comment.
    switch ((-((var42 ? ((var77 ?? var76) | (Float32x4.xyyw as int)) : (~(-27)))))){
      case 419028391: {
        switch (16){
          case 973403369: {
            var66 = ConcurrentModificationError(43);
            break;
          }
          case 973403371: {
            throw (true ? Float64x2List(32) : var32);
            break;
          }
          default: {
((var6).add(36));
            break;
          }
        }
        break;
      }
      case 419028392: {
        throw MapEntry<double, String>(0.612395929945897, 's8+');
        break;
      }
      default: {
        print(        var14.foo2_Extension1(null, (List<int>.filled(46, (DateTime.daysPerWeek as int))), 0));
        break;
      }
    }
    {
      int loc0 = 0;
      do {
        try {
          var68 = var68;
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var177 ??= MapEntry<int, double>(32, 0.15538742012965223);
          var130.forEach((loc1, loc2){
            var125 = var124;
          });
        }
        var18 = ((!((var42 ? var42 : false))) ? Uint32List(44) : Uint32List.fromList(Uint16List(4)));
      } while (++loc0 < 20);
    }
    return     fooE3(var184).foo3_Extension0(<int,int>{
      2147483647 : -89
    }, par2,     (var62).foo0_Extension1(Int8List(37), 0), par4 + 1);
  }

  Float32x4List foo3_Extension1(Int64List par1){
    return var28;
  }


}

extension fooE4 on Set<int> {
  Uint64List? foo4_Extension0(RuneIterator? par1, Uint32List par2, Float32x4List par3){
    throw Duration();
  }


}

mixin class X0 {
  Null fld0_0 = null;
  Runes fld0_1 = Runes('');
  ConcurrentModificationError fld0_2 = ConcurrentModificationError(28);
  RegExp fld0_3 = RegExp('\u2665b8EcE');

  @pragma("vm:never-inline")
  TypeError? foo0_0(MapEntry<String, String>? par1, int par2){
    if (par2 >= 13) {
      return TypeError();
    }    print(var69);
    try {
      {
        Int8List loc0 = (((Int8List.fromList((Uri.parseIPv4Address(var84))))).sublist(((var88).currentSize as int), (RangeError.checkNotNegative((19 ~/ (0.4807117339054394 % (-((false ? -8 : var76))))), '\u2665Al\u{1f600}APH', ('3r' ?? '@Z2')) as int)));
        print(UnsupportedError(''));
        {
          Expando<double>? loc1 = Expando<double>('SY');
          var170 = var170;
        }
      }
      {
        int loc0 = 0;
        do {
          if (var42) {
            var112 = Expando<double>('');
            switch (loc0){
              case 3196152065: {
                /**
                 ** Multi-line
                 ** documentation comment.
                 */
                var43 ??= ((var30[(var76--)]!).flagZ);
                break;
              }
              case 3196152070: {
                throw ((var110[-75]! ? var134[0.8857535077904959]! : (Duration() > (var46 - Duration()))) ? MapEntry<bool, int>(true, 32) : MapEntry<bool, int>(true, 12));
                break;
              }
              case 3196152075: {
                var123 ??= (true ? WeakReference<int>(1) : ((((<int,String>{
                  (var76--) : '9\u2665+'
                }).isEmpty) ? (!(true)) : var42) ? var123 : WeakReference<int>(34)));
                break;
              }
            }
          }
        } while (++loc0 < 31);
      }

    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      {
        Float32x4List? loc0 = (true ? var29 : Float32x4List(4));
        print(var111);
        {
          int loc1 = 45;
          while (--loc1 > 0){
            var83 = ((((-(0.8117518830646042))).isInfinite) ? RegExp('') : var83);
            var41 = var41;
          }
        }
      }
      if ((!(false))) {
        var145 = ((!(((((!(var42)) ? 0.048754204077705476 : var26[var130[(!(var42))]!]!)).isNegative))) ? <int,double>{
          ((var142[10]! ? (!(var134[var44]!)) : var150[var84]!) ? (var76++) : (++var76)) : var144[(--var76)]!,
          (Int32x4.xyxy as int) : (-(var44))
        } : var145);
        /**
         ** Multi-line
         ** documentation comment.
         */
        var115 ??= (((((var44 - 1)).isNaN) ? var94[var76]! : ((StringBuffer(30)).isNotEmpty)) ? Expando<int>('1x') : Expando<int>('\u{1f600}3'));
      }
    }    return new TypeError();
  }

@override
  @pragma("vm:always-consider-inlining")
  Set<double> call(String par1, bool par2, int par3, int par4){
    if (par4 >= 33) {
      return <double>{(((var106).add(-41)) ? var44 : 0.001257344702466745), ((!(true)) ? 0.8398433988455877 : ((0.2252043377369598).roundToDouble() as double)), ((true ? par2 : var42) ? (-(((var126[par2]! || false) ? 0.6626120052525359 : 0.6226605807664479))) : 0.6960459030957828), ((-(0.34299028521185504)) - 0.18855214096222772), (ln2 as double), (-((double.nan as double))), 0.04892118526281075};
    }    throw (Endian.host);
  }

  void run() {
    for (int loc0 = 0;loc0 < 39;loc0++){
      {
        int loc1 = 0;
        do {
          var22 = ((Uint64List(35)).sublist((Int32x4.wzwx as int), (var77 ?? 19)));
          var92 = Symbol('0a');
        } while (++loc1 < 42);
      }

    }
    for (int loc0 = 0;loc0 < 40;loc0++){
      var16 = ((Int32List(38)).sublist(Int32List(21)[(-(var8[var22[(Float32x4.wzxw as int)]!]!))]!, 8589934591));
      if ((!((!(true))))) {
        {
          int loc1 = 0;
          do {
            var44 /= loc1;
            var78 = fld0_0;
          } while (++loc1 < 45);
        }

      }
    }
  }
}

extension XE0 on X0 {
  Endian foo0_Extension0(Expando<bool>? par1, int par2){
    if (par2 >= 8) {
      return var2;
    }    for (int loc0 = 0;loc0 < 13;loc0++){
      return (Endian.big);
    }    return (Endian.little);
  }

  @pragma("vm:never-inline")
  Set<double>? foo0_Extension1(Set<String>? par1, int par2){
    if (par2 >= 31) {
      return null;
    }    for (int loc0 in Uint8List(17)){
      {
        int loc1 = 0;
        do {
          {
            Float32x4List? loc2 = Float32x4List(12);
            if (var94[(--var76)]!) {
              if (((-((0.01749176030395405 ?? 0.690888673334962))) > ((!(var42)) ? var80 : ((var42 ? -55 : var80) * (var44 + (var134[(-(0.6527541187214527))]! ? var80 : loc1)))))) {
                var108 = var108;
                var19 = Uint32List.fromList(Int8List.fromList(new Uint16List(42)));
              } else {
                try {
                  var15 = var15;
                } on OutOfMemoryError {
                  oom();
                } on StackOverflowError {
                  oom();
                } catch (exception, stackTrace) {
                  throw MapEntry<bool, int>(false, 17);
                }
                var136 = <double,double>{
                  (((-((~((-95 & (Int32x4.wxwy as int))))))).roundToDouble() as double) : 0.5651730645403665,
                  0.02854015734592208 : 0.0910658912167287,
                  0.9429482699837942 : (true ? var44 : 0.2667063023724541),
                  (-(var44)) : (log10e as double),
                  ((0.14966470276614496).abs() as double) : var44
                };
              }
              var3 = (Endian.host);
            }
          }
          var188 = var188;
        } while (++loc1 < 35);
      }

    }    return ((((true ? RuneIterator('m') : RuneIterator('@\u{1f600}'))).movePrevious()) ? var105 : <double>{0.4577751617399676, 0.2434654740839538, (tan(0.26111835774689596) as double), ((var42 ? var42 : var42) ? 0.8879262056223871 : (ln10 as double)), (true ? (0.4992744180039823 / var44) : var44), ((var42 ? var134[var44]! : var94[var76]!) ? ((0.18877839690741838).remainder((-((var42 ? 0.028701541149040888 : 0.6796162059468541)))) as double) : ((0.8947916353515908).ceilToDouble() as double))});
  }


}

class X1 with X0 {
  Uint32List fld1_0 = Uint32List(4);
  Int8List? fld1_1 = Int8List.fromList(Uint8List.fromList(<int>[-4, 12]));
  Map<String, double>? fld1_2 = <String,double>{
    'j' : 0.8697693922122024,
    'TQQ1d' : 0.042413567810190234,
    'K#T' : 0.7804010436992793,
    'k6IN@c' : 0.8585314602990086
  };

  Uint16List? foo1_0(int par1){
    if (par1 >= 25) {
      return Uint16List.fromList(Uint16List(9));
    }    /// Single-line documentation comment.
    try {
      if ((!((!(var42))))) {
        try {
          {
            int loc0 = 37;
            while (--loc0 > 0){
              break;

            }
          }
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          var86 = ((((var42 ? (var84 + 'mBYcc') : 'j')).isEmpty) ? ((!(false)) ? (((Symbol.unaryMinus) == var172) ? Runes('vbxXfk') : (var126[true]! ? var86 : new Runes('k\u2665fZ@'))) : Runes('B!x!P')) : Runes(''));
          var186 = var186;
        }
        if (true) {
          var37 ??= (Int32x4(10, 40, 42, 40) - ((false ? null : var37) ?? Int32x4.bool(true, false, true, false)));
        }
      } else {
        {
          int loc0 = 0;
          do {
            var149 = (true ? var148 : (Map<int, String>.of(var148)));
            /*
             * Multi-line
             * comment.
             */
            var46 -= (Duration() + Duration());
          } while (++loc0 < 33);
        }

      }
((new Int8List(46)).clear());
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      /*
       * Multi-line
       * comment.
       */
      if ((var42 ? var42 : (false ? true : ((var150[var140[var44]!]! && (var42 ? var134[((true ? var136[0.18223870816361842]! : var144[-47]!) % var44)]! : var110[-65]!)) && (!(true)))))) {
        for (int loc0 = 0;loc0 < 19;loc0++){
          continue;

        }
      } else {
        switch ((Float32x4.yxzz as int)){
          case 4084821942: {
            var106 = <int>{(~((var76 ^ -4294967295))), (++var76)};
            break;
          }
          case 4084821946: {
            return var15;
            break;
          }
          case 4084821950: {
            if (false) {
              var40 = var40;
            } else {
              {
                int loc0 = 13;
                while (--loc0 > 0){
                  var183 ??= MapEntry<String, bool>('E806', true);
                }
              }
            }
            break;
          }
        }
        for (int loc0 = 0;loc0 < 8;loc0++){
          // Single-line comment.
          var12 = ((Int16List.fromList(Int64List(31))).sublist((--var76), (DateTime.friday as int)));
        }
      }
      var19 = Uint32List.fromList(Int64List(48));
    }    return     foo1_0(par1 + 1);
  }

@override
  @pragma("vm:entry-point")
  Set<double> call(String par1, bool par2, int par3, int par4){
    var136.forEach((loc0, loc1){
      /**
       ** Multi-line
       ** documentation comment.
       */
      for (int loc2 in (base64Decode('nwwHE'))){
        var22 = Uint64List.fromList(<int>[43]);
        switch (((loc1 % 0.7749391597431544) ~/ var80)){
          case 3478394067: {
            if ((((!(var42)) && (false ? ((var88).movePrevious()) : true)) ? var42 : false)) {
              var56 = IndexError.withLength(38, 23);
            } else {
              /// Single-line documentation comment.
              var185 ??= var185;
            }
            break;
          }
          case 3478394077: {
            var128 = <bool,double>{
              true : 0.6268528660609197
            };
            break;
          }
          default: {
            var104 = var104;
            break;
          }
        }
      }
    });
(((Map<int, String>.from(<int,String>{
      var76 : var84,
      (par3++) : 'dT!nyX',
      (par4--) : '1#HL)'
    }))).addAll(<int,String>{
      (par3 ^ (Uint32List.bytesPerElement as int)) : (var84 * 35),
      (false ? var76 : var154[((0.11098498857019357).toStringAsExponential(var77))]!) : (var100[-8]! * 0),
      ...<int,String>{
        (var42 ? var8[-49]! : (((var110[-2147483647]! ? (6442450943 % var76) : (-((-(par4))))) <= 6442450943) ? -4294967296 : 46)) : (var85 ?? 'Z'),
        (--par3) : '',
        (-(par4)) : 'lgDfRz',
        (DateTime.monday as int) : ''
      },
      (~((~(var20[4294967296]!)))) : ''
    }));    return <double>{var44};
  }

  void run() {
    super.run();
    for (int loc0 in (Uint32List.fromList(Uint16List(18)))){
      break;

    }
  }
}

extension XE1 on X1 {
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  Uint16List foo1_Extension0(FormatException par1, MapEntry<int, String>? par2){
    print(Expando<bool>('bUJ2#'));
    {
      int loc0 = 0;
      do {
        switch ((var76--)){
          case 2016689871: {
            var8 = var8;
            break;
          }
          case 2016689880: {
            {
              int loc1 = 0;
              do {
                var12 = (Int16List.fromList(<int>[(Float32x4.wzww as int), ((false ? (~(-5)) : (-((++var76)))) << (var76--)),                 if (false)var146[(var76--)]!, loc1, 12]));
                {
                  num loc2 = 0.7823689403885054;
                  var129 = var128;
                  var32 = (((false ? (false | (0.44278218915506895 < var44)) : (!(var42))) ? true : var142[(~((~((++var76)))))]!) ? Float64x2List(36) : ((((Float64x2List(9)).sublist(-81, (var150[var84]! ? null : (var77 ?? null))))).sublist(((var42 ? ((var90).isEmpty) : (!(true))) ? -93 : -1), -75)));
                }
              } while (++loc1 < 22);
            }

            break;
          }
          default: {
            var114 = (false ? (var42 ? var114 : var114) : Expando<int>('a05v1T'));
            break;
          }
        }
      } while (++loc0 < 33);
    }
    return var14;
  }

  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  MapEntry<bool, String>? foo1_Extension1(Map<bool, double>? par1, ConcurrentModificationError par2){
    var109 = <String>{'p\u{1f600}8L'};
    {
      List<bool>? loc0 = var95;
      // Single-line comment.
      throw var80;
    }    return (var142[(Int32x4.wzxy as int)]! ? MapEntry<bool, String>(true, '6CvYg') : new MapEntry<bool, String>(true, 'h7YPBm'));
  }

  Int16List foo1_Extension2(){
    for (String loc0 in (((-2147483649 ?? var80) > ((bool.fromEnvironment(var84)) ? (47 - var80) : 25)) ? (<String>[((var56).toString()), (var42 ? ((var52).toString()) : 'x-'), 'u9\u2665(G'] ?? (<String>[var84] + (var100 + <String>['9oD\u{1f600}']))) : var100)){
      return Int16List.fromList(Int64List(11));
    }    return ((!(((-((var44 * 0.28207602518662833))) < ((var80 ?? 0.9051395740264768) * 0.34921845097910675)))) ? Int16List(31) : Int16List.fromList(Int8List(5)));
  }


}

class X2 with X0 {
  MapEntry<String, bool>? fld2_0 = MapEntry<String, bool>('z6(WTw', false);

  @pragma("vm:always-consider-inlining")
  @pragma("vm:never-inline")
  Endian foo0_Extension0(Expando<bool>? par1, int par2){
    if (par2 >= 20) {
      return var2;
    }    {
      int loc0 = 0;
      do {
        /// Single-line documentation comment.
        throw Uint8List.fromList(Int16List.fromList(Int32List.fromList(Uint32List(13))));
      } while (++loc0 < 17);
    }
    return ((false & true) ? (Endian.host) : var2);
  }

  @pragma("vm:prefer-inline")
  Set<double>? foo0_Extension1(Set<String>? par1, int par2){
    if (par2 >= 3) {
      return var105;
    }    switch ((-(((0.8297823825778832 ~/ var76) >> (~(var76)))))){
      case 3989961824: {
        var123 ??= var122;
        break;
      }
      case 3989961833: {
((<int>[7, (-4 | (~((true ? (false ? (++var76) : -72) : -22)))), -2147483647, (++var76), (43 & (var110[var8[var76]!]! ? var76 : -64))]).clear());
        break;
      }
      default: {
        print(FormatException('', 26, 13));
        break;
      }
    }    return (var42 ? var105 :     foo0_Extension1(var109, par2 + 1));
  }

  @pragma("vm:always-consider-inlining")
  @pragma("vm:prefer-inline")
  Uint32List foo2_0(Uint32List? par1, MapEntry<bool, int> par2, int par3){
    if (par3 >= 37) {
      return ((var43 ?? (!(var42))) ? Uint32List.fromList(Uint8List.fromList(Uint8List(40))) : var18);
    }    for (int loc0 = 0;loc0 < 46;loc0++){
      throw (true ? (var76--) : ((Int64List.bytesPerElement as int) | -36));
    }    return var18;
  }

@override
  Set<double> call(String par1, bool par2, int par3, int par4){
    if (par4 >= 46) {
      return <double>{(var44 + 0.7742640657333991), ((var45 ?? 0.8938563891310847) ?? ((0.23873607892044024 - (var110[var8[var154['z\u26651UJ\u{1f600}']!]!]! ? ((-(var44)) % 0.5061944853113599) : 0.08179868079202368)) % par3))};
    }    return     X2()(var132[((RuneIterator.at('', 30)).movePrevious())]!, var42, (-24 ^ (-(4294967297))), par4 + 1);
  }

  void run() {
    super.run();
    for (bool loc0 in var94){
      /// Single-line documentation comment.
      {
        int loc1 = 0;
        do {
          var165 = MapEntry<bool, String>(false, 'mX');
          var177 = new MapEntry<int, double>(39, 0.01142388311306397);
        } while (++loc1 < 15);
      }

    }
  }
}

extension XE2 on X2 {
  @pragma("vm:prefer-inline")
  MapEntry<bool, bool> foo2_Extension0(Map<String, double>? par1, Map<double, double>? par2, Map<int, int>? par3){
    var64 = StateError('ff&');    return MapEntry<bool, bool>(false, true);
  }

  @pragma("vm:never-inline")
  MapEntry<int, bool>? foo2_Extension1(Map<String, int> par1){
    var132.forEach((loc0, loc1){
      try {
        var31 = new Int32x4List(8);
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        /**
         ** Multi-line
         ** documentation comment.
         */
        var182 = var182;
      }
      {
        int loc2 = 0;
        do {
          // Single-line comment.
          var37 = Int32x4(24, 23, 4, 29);
          var9 = Uint8List.fromList(Uint64List.fromList(Int32List.fromList(Int64List.fromList(Int16List.fromList(Uint32List(34))))));
        } while (++loc2 < 27);
      }

    });    return (var42 ? new MapEntry<int, bool>(7, false) : MapEntry<int, bool>(27, false));
  }


}

main() {
  try {
    foo0(var12, (var150[var84]! ? var133 : (false ? <bool,String>{
      true : 'V\u2665XR+y'
    } : <bool,String>{
      false : 'tzy9TO!',
      true : ''
    })), (false ? var4 : (var42 ? ByteData(40) : ByteData(20))), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1(var174, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    foo2(ByteData(41), (true ? var28[((36 >= 1) ? var76 : var76)]! : (((!((var42 ? var42 : var42))) ? false : false) ? Float32x4.zero() : Float32x4.zero())), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo2() throws');
  }
  try {
    foo3(var161, StackOverflowError());
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo3() throws');
  }
  try {
    var62.foo0_Extension0(<double,int>{
      0.6223591489602782 : 14,
      0.43309044089850923 : -72,
      0.5761969965924073 : -2,
      0.8199880515927868 : -34
    }, (var42 ? var158 : MapEntry<bool, bool>(false, false)), Expando<int>('m9P'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var62.foo0_Extension0() throws');
  }
  try {
    (var62).foo0_Extension1(Int8List(29), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var62).foo0_Extension1() throws');
  }
  try {
    var62.foo0_Extension2((true ? null : var59));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var62.foo0_Extension2() throws');
  }
  try {
    var142.foo1_Extension0(var188, Expando<bool>('v'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var142.foo1_Extension0() throws');
  }
  try {
    (var14).foo2_Extension0(<String,double>{
      'fZ\u{1f600}' : 0.24768013855220128,
      'U\u2665\u{1f600}@RK' : 0.22984143442320626,
      'o' : 0.12494907789063392
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var14).foo2_Extension0() throws');
  }
  try {
    var14.foo2_Extension1(MapEntry<double, int>(0.8369861392203687, 2), (var12 ?? Int64List.fromList(Int16List(32))), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var14.foo2_Extension1() throws');
  }
  try {
    (var14).foo2_Extension2(<double,int>{
      0.7324608472130244 : 33,
      0.6908000518009809 : 19,
      0.9020128671210088 : -82,
      0.6049193598820682 : 46
    }, var78, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var14).foo2_Extension2() throws');
  }
  try {
    fooE3(var184).foo3_Extension0(<int,int>{
      -67 : 2,
      -87 : 9007199254740991,
      20 : -98,
      -1 : 11
    }, (true ? <String,int>{
      'ok\u2665rMX' : -75,
      'Uj LG' : 34,
      ')0TI\u2665' : 33
    } : <String,int>{
      'Itv' : -62
    }), var150, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE3(var184).foo3_Extension0() throws');
  }
  try {
    var184.foo3_Extension1(Int64List.fromList(new Uint16List(49)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var184.foo3_Extension1() throws');
  }
  try {
    fooE4(var106).foo4_Extension0(var89, var18, (true ? Float32x4List(40) : new Float32x4List(48)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE4(var106).foo4_Extension0() throws');
  }

  try {
    X0().foo0_0(var189, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0()((Uri.decodeQueryComponent(var140[var112[(~((var76 >> var8[9007199254740992]!)))]!]!)), true, (-(var130[((var6[1]!).isEven)]!)), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    X0().foo0_Extension0(Expando<bool>('cG\u{1f600}'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension0 throws');
  }
  try {
    X0().foo0_Extension1(<String>{'h\u{1f600}ehd1', 'n\u{1f600}cjz\u{1f600}0', 'SLvw9v)', 'R-Q2-', 'O\u2665o9f('}, 0);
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
    X1()(((var84).trimLeft()), var142[(Duration.microsecondsPerSecond as int)]!, (var76--), (var76--));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    X1().foo1_Extension0(var72, MapEntry<int, String>(4, 'Nwj)62'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension0 throws');
  }
  try {
    XE1(X1()).foo1_Extension1(<bool,double>{
      true : 0.9784414602100483
    }, ConcurrentModificationError(5));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE1(X1()).foo1_Extension1 throws');
  }
  try {
    X1().foo1_Extension2();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension2 throws');
  }
  try {
    X2().foo2_0(((Uint32List(5)).sublist((++var76), (Int32x4.zyzy as int))), var162, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_0 throws');
  }
  try {
    X2()((('\u{1f600}').substring((var42 ? var76 : (-(var76))), null)), (((!(var42)) || var142[-2147483648]!) ? var42 : (!(((0.9209221397282533).isNegative)))), var76, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2() throws');
  }
  try {
    X2().foo2_Extension0(((!((!(var94[(++var76)]!)))) ? (var42 ? <String,double>{
      'ntHshfU' : 0.9358126869029407,
      't MeA' : 0.421445085361038
    } : <String,double>{
      'C(O' : 0.7552532991019381,
      'vO\u{1f600}HWDC' : 0.019568420592050217,
      'tvhp0Us' : 0.4063785845770209
    }) : <String,double>{
      '&lNDq' : 0.1633597871903476
    }), <double,double>{
      0.7141975946804776 : 0.8261898120270178
    }, var147);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_Extension0 throws');
  }
  try {
    (X2()).foo2_Extension1(var154);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X2()).foo2_Extension1 throws');
  }
  try {
    X0().foo0_0(var189, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0()(((true ^ var42) ? (true ? var84 : '6D\u26658v') : ((false ? 'e' : 'xw-E2d') ?? var140[0.5678246700898041]!)), var94[(var76--)]!, (var76--), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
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

}