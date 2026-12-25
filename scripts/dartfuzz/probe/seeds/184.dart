// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 184 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
RangeError? var0 = RangeError(42);
ConcurrentModificationError? var1 = ConcurrentModificationError(49);
MapEntry<double, int>? var2 = MapEntry<double, int>(0.863662255949397, 35);
Endian var3 = (Endian.host);
Endian? var4 = (Endian.big);
ByteData var5 = ByteData(40);
ByteData? var6 = ByteData(35);
Int8List var7 = Int8List(39);
Int8List? var8 = Int8List(40);
Uint8List var9 = Uint8List(24);
Uint8List? var10 = Uint8List(28);
Uint8ClampedList var11 = new Uint8ClampedList(11);
Uint8ClampedList? var12 = Uint8ClampedList.fromList(Uint8ClampedList(6));
Int16List var13 = Int16List.fromList(Uint16List(38));
Int16List? var14 = Int16List.fromList(Int8List(39));
Uint16List var15 = Uint16List.fromList(<int>[-51, ...<int>[3], -19, -4294967295, -2147483649]);
Uint16List? var16 = Uint16List.fromList(Int8List.fromList(Uint8ClampedList.fromList(Uint8List(40))));
Int32List var17 = Int32List.fromList(Int32List(4));
Int32List? var18 = Int32List.fromList(Uint32List(20));
Uint32List var19 = Uint32List.fromList(Int8List.fromList(Int8List.fromList(Int8List(21))));
Uint32List? var20 = Uint32List.fromList(Int8List.fromList(new Uint8List(7)));
Int64List var21 = Int64List(39);
Int64List? var22 = Int64List(47);
Uint64List var23 = Uint64List.fromList(Uint8ClampedList(24));
Uint64List? var24 = Uint64List.fromList(Uint16List.fromList(Uint8List(34)));
Float32List var25 = Float32List.fromList(<double>[0.8407327131475555, 0.30838780027340984, 0.17252308928842663, 0.271454266946649, 0.2192722475303175, 0.6220574830345493]);
Float32List? var26 = Float32List(0);
Float64List var27 = Float64List(9);
Float64List? var28 = Float64List.fromList(Float32List.fromList(Float64List(29)));
Float32x4List var29 = Float32x4List(21);
Float32x4List? var30 = new Float32x4List(28);
Int32x4List var31 = Int32x4List(12);
Int32x4List? var32 = Int32x4List(4);
Float64x2List var33 = Float64x2List(30);
Float64x2List? var34 = Float64x2List(15);
Float32x4 var35 = Float32x4.zero();
Float32x4? var36 = Float32x4(0.49140414307338853, 0.7526538878941945, 0.998575154887072, 0.2538265580138579);
Int32x4 var37 = Int32x4.fromFloat32x4Bits(Float32x4.splat(0.21268829139531908));
Int32x4? var38 = Int32x4.fromFloat32x4Bits(Float32x4.zero());
Float64x2 var39 = Float64x2.splat(0.9595841075083577);
Float64x2? var40 = Float64x2.zero();
Deprecated var41 = Deprecated('');
Deprecated? var42 = Deprecated('Re');
bool var43 = true;
bool? var44 = false;
double var45 = 0.5660162196152067;
double? var46 = 0.6428390091548664;
Duration var47 = new Duration();
Duration? var48 = new Duration();
Error var49 = Error();
Error? var50 = Error();
AssertionError var51 = AssertionError(5);
AssertionError? var52 = AssertionError(1);
TypeError var53 = TypeError();
TypeError? var54 = TypeError();
ArgumentError var55 = ArgumentError.value(41, 'H\u2665', 5);
ArgumentError? var56 = ArgumentError.value(35, 'UewGx', 48);
RangeError var57 = RangeError.value(0.12235542288806833, 'xlrkMD', '\u{1f600}\u{1f600}q#tf');
RangeError? var58 = RangeError(47);
IndexError var59 = IndexError(48, 10, 'GVVtdie', 'GUzn\u{1f600}R(', 2);
IndexError? var60 = IndexError(12, 13, '3#!Mua', 'fFr\u2665\u{1f600}', 38);
UnsupportedError var61 = UnsupportedError('K1');
UnsupportedError? var62 = UnsupportedError('p\u2665T\u{1f600}\u2665J');
UnimplementedError var63 = UnimplementedError('b');
UnimplementedError? var64 = UnimplementedError('Ham');
StateError var65 = StateError('');
StateError? var66 = StateError('');
ConcurrentModificationError var67 = ConcurrentModificationError(14);
ConcurrentModificationError? var68 = new ConcurrentModificationError(25);
StackOverflowError var69 = new StackOverflowError();
StackOverflowError? var70 = StackOverflowError();
Exception var71 = Exception(13);
Exception? var72 = Exception(42);
FormatException var73 = FormatException('e0ltU@', 18, 5);
FormatException? var74 = FormatException('jd\u2665pTk', 24, 47);
IntegerDivisionByZeroException var75 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var76 = IntegerDivisionByZeroException();
int var77 = -2147483647;
int? var78 = -5;
Null var79 = null;
Null? var80 = null;
num var81 = -42;
num? var82 = 0.3485186418630568;
RegExp var83 = new RegExp('3Yn5vI#');
RegExp? var84 = RegExp('s4\u2665\u2665fi');
String var85 = 'AA+\u{1f600}0';
String? var86 = 'k\u{1f600}sY';
Runes var87 = Runes('+\u{1f600}XcPHt');
Runes? var88 = Runes('S!SPaKb');
RuneIterator var89 = RuneIterator.at('v', 44);
RuneIterator? var90 = RuneIterator.at('', 41);
StringBuffer var91 = StringBuffer(35);
StringBuffer? var92 = StringBuffer(48);
Symbol var93 = Symbol('J3Qsu');
Symbol? var94 = new Symbol('tdF');
List<bool> var95 = <bool>[true, true];
List<bool>? var96 = <bool>[true, false, true];
List<double> var97 = Float64List(13);
List<double>? var98 = <double>[0.6026023919059496, 0.22527649207203426, 0.5683554427884671, 0.6414578155880736, 0.3071657264046279];
List<int> var99 = Int64List.fromList(Uint32List(8));
List<int>? var100 = <int>[for (int loc0 in <int>{47, -19, -53, 4294967297, 3})
-6, -96, 7];
List<String> var101 = <String>['s', '--', '', 'V', 'i'];
List<String>? var102 = <String>['UE', 'S5'];
Set<bool> var103 = <bool>{false, false};
Set<bool>? var104 = <bool>{false, true, true, true, true};
Set<double> var105 = <double>{0.4638829144740737, 0.007768480864259075, 0.6077061542229196};
Set<double>? var106 = <double>{0.664501919462953, 0.22598273382565548, 0.29577206779779586, 0.022440361291703903, 0.3080175479314189, 0.08575355303670562};
Set<int> var107 = <int>{13, 4294967296};
Set<int>? var108 = <int>{31, if (true)49
else -4294967295};
Set<String> var109 = <String>{'u!j+7'};
Set<String>? var110 = <String>{'W!m9Tc(', 'Z', '+X', 'Fxgl', '+'};
Expando<bool> var111 = new Expando<bool>('');
Expando<bool>? var112 = new Expando<bool>('nb9vcZ+');
Expando<double> var113 = Expando<double>('&');
Expando<double>? var114 = Expando<double>('\u2665R');
Expando<int> var115 = Expando<int>('jAjx');
Expando<int>? var116 = Expando<int>('dNvOa');
Expando<String> var117 = Expando<String>('');
Expando<String>? var118 = Expando<String>('SW \u{1f600}JFN');
WeakReference<bool> var119 = WeakReference<bool>(true);
WeakReference<bool>? var120 = new WeakReference<bool>(true);
WeakReference<double> var121 = WeakReference<double>(0.7586228940625925);
WeakReference<double>? var122 = WeakReference<double>(0.7940609686349255);
WeakReference<int> var123 = WeakReference<int>(17);
WeakReference<int>? var124 = WeakReference<int>(38);
WeakReference<String> var125 = WeakReference<String>('95yi#N+');
WeakReference<String>? var126 = WeakReference<String>('');
Map<bool, bool> var127 = <bool,bool>{
  false : true,
  false : true,
  true : true,
  true : false,
  false : false,
  true : false
};
Map<bool, bool>? var128 = <bool,bool>{
  false : true,
  false : true,
  false : true,
  false : true,
  true : true,
  true : true
};
Map<bool, double> var129 = <bool,double>{
  true : 0.984363976061764,
  false : 0.6809381788628817,
  true : 0.7567361402036556,
  false : 0.4815528881690371,
  true : 0.811000244527611
};
Map<bool, double>? var130 = <bool,double>{
  false : 0.8151796958098159
};
Map<bool, int> var131 = <bool,int>{
  false : 32,
  true : -96,
  false : 4294967297,
  false : 20,
  true : 49
};
Map<bool, int>? var132 = <bool,int>{
  true : -4294967295,
  false : -94,
  false : -17,
  false : -32
};
Map<bool, String> var133 = <bool,String>{
  false : 'jC7!',
  true : 'zW\u2665o4O',
  true : 'r@'
};
Map<bool, String>? var134 = <bool,String>{
  false : '',
  false : 'qw2f',
  true : 'yQ+',
  false : 'Uk+NPs\u{1f600}'
};
Map<double, bool> var135 = <double,bool>{
  0.8400724185158125 : true,
  0.757092678803303 : true
};
Map<double, bool>? var136 = <double,bool>{
  0.06037899852097173 : false,
  0.5819150745833739 : true,
  0.9057058629378604 : false,
  0.5284852170116675 : true,
  0.28750030165627505 : true
};
Map<double, double> var137 = <double,double>{
  0.8614843326673576 : 0.07139542869304671
};
Map<double, double>? var138 = <double,double>{
  0.5565686265159133 : 0.5721518630715136
};
Map<double, int> var139 = <double,int>{
  0.22075141363219908 : 6,
  0.5916129911350048 : 17,
  0.5999101626578824 : 18,
  0.39610120625609224 : -2147483649
};
Map<double, int>? var140 = <double,int>{
  0.5766836719363497 : 27,
  0.5629114115514903 : 33,
  0.3143525443863584 : -9,
  0.8187728680405622 : -19
};
Map<double, String> var141 = <double,String>{
  0.6589751364156861 : '1jk jI',
  0.930424820292608 : 'B',
  0.8547429433038067 : '&&\u2665',
  0.23129966090967535 : '\u{1f600}\u26658G '
};
Map<double, String>? var142 = <double,String>{
  0.9189225262398671 : 'r7@3nZ',
  0.016228932182380085 : 'ynIz\u{1f600}Iq'
};
Map<int, bool> var143 = <int,bool>{
  20 : true,
  -81 : false,
  46 : true,
  -45 : true,
  -47 : true
};
Map<int, bool>? var144 = <int,bool>{
  2147483648 : false,
  6442450944 : false,
  -2147483648 : false,
  46 : false
};
Map<int, double> var145 = <int,double>{
  11 : 0.9895158278545074
};
Map<int, double>? var146 = <int,double>{
  45 : 0.13094962368656127,
  -14 : 0.41678958282835266
};
Map<int, int> var147 = <int,int>{
  -40 : 6442450945,
  -72 : 1,
  3 : 4,
  -53 : 1
};
Map<int, int>? var148 = <int,int>{
  6442450944 : -88,
  -0 : -91,
  -69 : -48,
  -36 : -75,
  3 : 13
};
Map<int, String> var149 = <int,String>{
  23 : 'th',
  -84 : 'lcp1Ps',
  -25 : 'g',
  -20 : '4zvC1',
  8 : 'Q\u2665yt\u{1f600}t9',
  23 : ''
};
Map<int, String>? var150 = <int,String>{
  -72 : '7pK#tSV',
  -50 : 'X3\u2665K'
};
Map<String, bool> var151 = <String,bool>{
  'DZDj' : false
};
Map<String, bool>? var152 = <String,bool>{
  'q+7-MnS' : true
};
Map<String, double> var153 = <String,double>{
  '' : 0.28314611691729674,
  'pY+' : 0.5973861285110174,
  '\u2665\u{1f600}2sp' : 0.39938674705163957,
  '3c-UP\u2665' : 0.5116430688276786,
  'Oc\u{1f600}in' : 0.8139938792688458
};
Map<String, double>? var154 = <String,double>{
  'j\u{1f600}3NRc' : 0.3106934595699773,
  '5w6f2' : 0.4787232678557909,
  'cWx' : 0.35483753551635655,
  'rYJK' : 0.10994879797158752
};
Map<String, int> var155 = <String,int>{
  'SnrHB#\u{1f600}' : -70,
  't3HKB9' : -48,
  'bT\u2665\u{1f600}' : 25
};
Map<String, int>? var156 = <String,int>{
  'WY9B' : 9,
  'z1(B' : -63,
  '\u2665Y' : -54
};
Map<String, String> var157 = <String,String>{
  '\u2665oup' : 'Lw!\u26655',
  'Lv7oz+' : 'gF',
  '&z\u2665\u{1f600}L\u2665y' : 'jIdPnZ\u2665'
};
Map<String, String>? var158 = <String,String>{
  'p\u2665!uJ' : '',
  'RBHgS' : 'fU',
  '7R' : '0y)6\u{1f600}&\u2665',
  'SK4lI4D' : 'qx',
  'uO+qNKX' : 'Kc70rV'
};
MapEntry<bool, bool> var159 = new MapEntry<bool, bool>(true, false);
MapEntry<bool, bool>? var160 = MapEntry<bool, bool>(false, true);
MapEntry<bool, double> var161 = MapEntry<bool, double>(true, 0.6771069909927111);
MapEntry<bool, double>? var162 = MapEntry<bool, double>(true, 0.6140119016484964);
MapEntry<bool, int> var163 = MapEntry<bool, int>(false, 19);
MapEntry<bool, int>? var164 = MapEntry<bool, int>(true, 18);
MapEntry<bool, String> var165 = MapEntry<bool, String>(true, 'jei3U');
MapEntry<bool, String>? var166 = MapEntry<bool, String>(true, '9\u2665(8Nj6');
MapEntry<double, bool> var167 = new MapEntry<double, bool>(0.47272119009016733, true);
MapEntry<double, bool>? var168 = MapEntry<double, bool>(0.9205027084588606, true);
MapEntry<double, double> var169 = MapEntry<double, double>(0.8633166310346698, 0.1968782218390568);
MapEntry<double, double>? var170 = MapEntry<double, double>(0.527448733719958, 0.4103006651303238);
MapEntry<double, int> var171 = MapEntry<double, int>(0.5732780173533667, 0);
MapEntry<double, int>? var172 = MapEntry<double, int>(0.8887910235632075, 2);
MapEntry<double, String> var173 = MapEntry<double, String>(0.6720543653942656, '');
MapEntry<double, String>? var174 = MapEntry<double, String>(0.1536348368309115, '\u26653');
MapEntry<int, bool> var175 = MapEntry<int, bool>(34, false);
MapEntry<int, bool>? var176 = MapEntry<int, bool>(30, false);
MapEntry<int, double> var177 = MapEntry<int, double>(19, 0.574606510320893);
MapEntry<int, double>? var178 = MapEntry<int, double>(37, 0.280708910786564);
MapEntry<int, int> var179 = MapEntry<int, int>(9, 0);
MapEntry<int, int>? var180 = MapEntry<int, int>(28, 33);
MapEntry<int, String> var181 = MapEntry<int, String>(22, '0DM10');
MapEntry<int, String>? var182 = MapEntry<int, String>(0, 'M5\u2665\u{1f600}');
MapEntry<String, bool> var183 = MapEntry<String, bool>('psgE8', false);
MapEntry<String, bool>? var184 = new MapEntry<String, bool>('rvYch\u2665', true);
MapEntry<String, double> var185 = MapEntry<String, double>('UIA6', 0.785276827644557);
MapEntry<String, double>? var186 = MapEntry<String, double>('2-)XwuP', 0.6771185250925105);
MapEntry<String, int> var187 = MapEntry<String, int>('#9B\u26656', 31);
MapEntry<String, int>? var188 = MapEntry<String, int>('mKFK0k', 16);
MapEntry<String, String> var189 = new MapEntry<String, String>('', 'c\u{1f600}j0');
MapEntry<String, String>? var190 = MapEntry<String, String>('A\u{1f600}eSs', ' j8Vr');

@pragma("vm:entry-point")
@pragma("vm:prefer-inline")
Error foo0(Null? par1, MapEntry<double, bool> par2, Float32List? par3, int par4){
  if (par4 >= 12) {
    return var49;
  }(((List<int>.empty())).removeRange((var77--), (~((Float32x4.yzxz as int)))));
  try {
    var151.forEach((loc0, loc1){
      var12 = Uint8ClampedList.fromList(Uint8ClampedList(47));
      {
        int loc2 = 0;
        do {
          var62 ??= UnimplementedError('n4-w)');
          var127 = <bool,bool>{
            true : false,
            true : true,
            true : true,
            false : false,
            false : false,
            true : false
          };
        } while (++loc2 < 39);
      }

    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (exception, stackTrace) {
    throw var47;
  } finally {
    {
      int loc0 = 0;
      do {
        // Single-line comment.
        for (Float32x4 loc1 in Float32x4List(41)){
((var149).addAll(<int,String>{
            32 : var141[var45]!
          }));
          // Single-line comment.
          var114 = Expando<double>('e(');
        }
        print(<double,String>{
          0.7038250783251538 : 'zw@',
          (e as double) : var85
        });
      } while (++loc0 < 20);
    }

  }  return   foo0(null, MapEntry<double, bool>(0.19801923172661506, true), var26, par4 + 1);
}

@pragma("vm:prefer-inline")
Int16List foo1(List<int>? par1, UnimplementedError par2, Map<String, int> par3){
  throw IndexError(45, 22, 'Ye\u2665E', '', 24);
}

@pragma("vm:never-inline")
Map<bool, String>? foo2(Int32List par1, MapEntry<bool, bool> par2, double? par3, int par4){
  if (par4 >= 5) {
    return var134;
  }  var59 = IndexError(46, 18, 'dai)hM', 'KFY-9', 14);
  var15 = (Uint16List.fromList((var43 ? var19 : (Uri.parseIPv6Address((false ? '&HXH+\u2665' : 'WAgz9'), (-((~(4294967295)))), ((0.05774119458429927 <= 34) ? var78 : var78))))));  return <bool,String>{
    (var151['F53ULww']! ? false : (var47 < var47)) : ('\u2665' + ((var133[var43]!).substring(var77, -53))),
    var151[((StateError('CL1xK')).toString())]! : 'S',
    true : var117[var7[var77]!]!
  };
}

@pragma("vm:prefer-inline")
@pragma('')
MapEntry<int, String>? foo3(ArgumentError par1, Map<bool, int> par2){
  print(((bool.hasEnvironment('b\u{1f600}')) ? var143 : <int,bool>{
    var77 : (-95 < var81),
    (Float32x4.ywzy as int) : true,
    var77 : (!(var151[var85]!)),
    (var43 ? var23[(var143[43]! ? -39 : -82)]! : (var43 ? (~(var115[var99[-49]!]!)) : 2)) : var111[var77]!
  }));  return var182;
}

extension fooE0 on Map<bool, int> {
  Map<String, bool> foo0_Extension0(Map<bool, double>? par1, Symbol? par2){
    var24 = (Uint64List.fromList(Int16List.fromList(Int16List.fromList(Uint8List.fromList(Int8List(33))))));
    throw WeakReference<bool>(false);
  }


}

extension fooE1 on WeakReference<String> {
  @pragma("vm:always-consider-inlining")
  Int16List foo1_Extension0(int par1){
    if (par1 >= 42) {
      return var13;
    }    print(<bool,String>{
      true : 'C',
      ((((~(22))).isEven) || false) : (((var85 * 10)).padLeft(30, '')),
      var43 : (((exp(0.9269675595535798) as double)).toStringAsPrecision((1 << -11)))
    });
    try {
      switch (-83){
        case 3144752111: {
          for (int loc0 in Uint8ClampedList(23)){
            var15 = ((((-(Duration())) > Duration()) ? ((var149[7]!).isEmpty) : true) ? Uint16List(9) : var15);
            for (int loc1 = 0;loc1 < 40;loc1++){
              {
                Map<bool, int> loc2 = <bool,int>{
                  true : (~((var151['UP-lE6']! ? var19[var77]! : (++var77)))),
                  var43 : (Int32x4.zwyy as int),
                  var143[-40]! : (Float32x4.xzyy as int),
                  var43 : 47,
                  false : 41
                };
                var163 = MapEntry<bool, int>(false, 0);
                var116 ??= Expando<int>('h)\u{1f600}7yVp');
              }
              var100 = (((var135[0.09007761132816472]! ? 8 : 0.8350464858158285) == var105) ? Uint64List(48) : (var7 ?? var13));
            }
          }
          break;
        }
        case 3144752120: {
((Uint32List(25)).fillRange((0.04025461489884752 ~/ var81), ((false ? 5 : (var111[-33]! ? 19 : var77)) >> -91), (Int32x4.wwzw as int)));
          break;
        }
        case 3144752129: {
          var189 = var189;
          break;
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      print(<bool,double>{
        (((((((var83).isUnicode) ? Duration() : Duration()) <= var47) ? var45 : var45) >= var45) ? (var143[(var77++)]! ? ((<int>{var15[(var77--)]!, (((~(22)) & (0 ~/ var45)) >> var17[(var77++)]!), var23[(true ? var77 : var23[(-(-27))]!)]!}).add(var77)) : var43) : var143[(DateTime.wednesday as int)]!) : (-((((++var77)).truncateToDouble() as double))),
        (bool.fromEnvironment(var133[((var37).flagY)]!)) : (0.7558201937570905 % 0.6675984463397263),
        ((!(var43)) ? (38 >= -9007199254740992) : (Duration() > Duration())) : (-(var153['S\u26652r']!))
      });
    }    return (false ?     var125.foo1_Extension0(par1 + 1) : var13);
  }

  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
  Map<double, int>? foo1_Extension1(WeakReference<double> par1){
    print(<int,bool>{
      var77 : var43,
      ((var77 >>> (Uint8ClampedList.bytesPerElement as int)) >>> 2147483647) : true,
      (((((var83).isCaseSensitive) ? -4294967295 : var77) ^ (~(8589934591))) >> -64) : (!(((var101[var77]!).isNotEmpty))),
      (unicodeReplacementCharacterRune as int) : false
    });    return ((new Duration() >= (Duration() * var81)) ? <double,int>{
      (-(var45)) : -8,
      (double.infinity as double) : (Float32x4.ywzy as int)
    } : <double,int>{
      var97[(false ? ((var43 ? 32 : var19[20]!) | -49) : (var77 >> var77))]! : (Int32x4.xxwx as int)
    });
  }

  Float64x2List foo1_Extension2(MapEntry<bool, double> par1, int par2){
    if (par2 >= 14) {
      return (((((new Runes('!7v')).iterator)).moveNext()) ? Float64x2List(26) : var33);
    }    for (int loc0 = 0;loc0 < 16;loc0++){
      throw IndexError(4, 21, 'GM)9', '\u{1f600}376FD4', 11);
    }
    try {
      if ((!((!(false))))) {
        var44 ??= var44;
        if (((((RegExp('')).isUnicode) && var43) ? ((true ? var47 : (var43 ? (-(Duration())) : Duration())) > new Duration()) : false)) {
          var136 = (((((Int32x4.bool(false, false, false, false) ?? Int32x4.fromFloat32x4Bits(Float32x4.splat(0.671039818779756))) ?? Int32x4.bool(false, false, false, true))).flagY) ? (((true ? false : false) ? var43 : false) ? var135 : var135) : var135);
          print(MapEntry<double, String>(0.7470660631296326, 'mXk7k\u{1f600}b'));
        }
      }
      return       (var125).foo1_Extension2((false ? MapEntry<bool, double>(true, 0.16428072251913828) : MapEntry<bool, double>(true, 0.16533418172592396)), par2 + 1);
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      switch (var155['C4OV)C']!){
        case 1259793074: {
          var154 = var153;
          break;
        }
        case 1259793082: {
          var126 ??= new WeakReference<String>('!');
          break;
        }
        case 1259793090: {
          if (((var83).isUnicode)) {
            var25 = (((var45).isInfinite) ? ((true ^ var43) ? Float32List(46) : var25) : (((Int32x4(35, 17, 49, 30)).flagY) ? Float32List.fromList(Float32List(33)) : ((Float32List(38)).sublist(-21, -6))));
            {
              ByteData loc0 = ByteData(14);
              var42 = (deprecated);
              var181 = var181;
            }
          }
          break;
        }
      }
    } finally {
      if ((((!((!((!(var127[var151[var101[-44]!]!]!)))))) ? ((RegExp('Y)\u2665CtM')).isDotAll) : (var143[(var78 ?? (Float32x4.wyww as int))]! ? var95[(var143[var77]! ? var131[(Duration() < (var47 * var77))]! : 16)]! : true)) | ((var95[(var77++)]! ? var44 : var44) ?? (!(((('K\u{1f600}!a2').isNotEmpty) ? ((!(var143[26]!)) && (true ? true : var43)) : true)))))) {
        var104 = (false ? <bool>{var135[var153[(false ? var149[var19[-15]!]! : var141[0.08317413151660336]!)]!]!, (Duration() <= (var111[(var77--)]! ? Duration() : var47)), var43} : <bool>{(!(((var149).isNotEmpty))), (var43 && (((-(var45))).isNegative)), (0.4757126491196162 > var45), ((var83).isCaseSensitive), var43});
      }
(((Uri.parseIPv4Address(var85))).fillRange((++var77), (var78 ?? (var77 << (-((++var77))))), (Int32x4.wxwx as int)));
    }    return Float64x2List(22);
  }


}

extension fooE2 on MapEntry<double, String> {
  @pragma("vm:always-consider-inlining")
  Float64List foo2_Extension0(Float32x4? par1){
    return Float64List.fromList(Float32List.fromList(Float32List.fromList(Float32List(3))));
  }

  bool foo2_Extension1(int par1){
    if (par1 >= 11) {
      return false;
    }    var137.forEach((loc0, loc1){
      if (((((var85).padLeft(27, ''))).endsWith(((true ? var95[(--var77)]! : ((true ? var43 : (false ? true : true)) | true)) ? var133[(0.6792448269505995 >= var81)]! : ((var101[var7[var7[-5]!]!]!).padRight(1, '')))))) {
        var166 ??= MapEntry<bool, String>(true, 'z\u2665n\u{1f600}\u{1f600}0x');
        if ((((RegExp('Yal')).isDotAll) ?? (false ? ((RuneIterator.at('c6', 36)).movePrevious()) : (('').isEmpty)))) {
          /*
           * Multi-line
           * comment.
           */
          switch (37){
            case 2905897617: {
              if (false) {
                var147 = ((!((((var83).isDotAll) ? ((var89).moveNext()) : true))) ? var147 : <int,int>{
                  -2 : 25,
                  -7 : 11,
                  48 : 8
                });
                var146 = var145;
              }
              break;
            }
            case 2905897621: {
              for (Float32x4 loc2 in Float32x4List(4)){
                /**
                 ** Multi-line
                 ** documentation comment.
                 */
                var47 = Duration();
              }
              break;
            }
            default: {
              var96 = var95;
              break;
            }
          }
        } else {
          for (int loc2 = 0;loc2 < 12;loc2++){
            var52 = (true ? var52 : (((!(true)) ? (var43 || var143[var139[var113[var139[var129[true]!]!]!]!]!) : var43) ? AssertionError(1) : AssertionError(11)));
            return;

          }
        }
      }
      {
        int loc2 = 0;
        do {
          var33 = var33;
        } while (++loc2 < 9);
      }

    });
    if (var43) {
      for (double loc0 in var25){
        var79 = (        var173.foo2_Extension1(par1 + 1) ? null : null);
      }
      for (int loc0 = 0;loc0 < 44;loc0++){
        for (int loc1 = 0;loc1 < 19;loc1++){
          return (((var43 ? <int,String>{
            (var77--) : var85
          } : <int,String>{
            var7[((('yp8!').endsWith(var85)) ? loc1 : (Int32x4.yyxz as int))]! : '4Vt!',
            (true ? (--var77) : (Float32x4.zxxx as int)) : var117[18]!,
            (false ? -99 : (var77++)) : var101[-6]!,
            -22 : ('gDM' ?? (((var43 ? MapEntry<int, String>(9, 'd') : var181)).toString()))
          })).isNotEmpty);
        }
      }
    } else {
      for (Float32x4 loc0 in Float32x4List(7)){
        throw ByteData(32);
      }
    }    return var43;
  }


}

extension fooE3 on Exception {
  @pragma("vm:entry-point")
@pragma('fb(Y')
  Error foo3_Extension0(){
    /*
     * Multi-line
     * comment.
     */
    var83 = var83;    return Error();
  }

  @pragma("vm:never-inline")
  Set<String>? foo3_Extension1(bool par1, Map<int, int> par2, int par3){
    if (par3 >= 32) {
      return <String>{'2\u{1f600}Cq', var85, (((!(false)) ^ (Duration() >= var47)) ? '03sST2T' : var85), 'sj&dT', ((var65).toString()), var117[(-(-58))]!};
    }    if ((false ? par1 :     (var173).foo2_Extension1(0))) {
      {
        int loc0 = 0;
        do {
          var58 = IndexError.withLength(35, 32);
        } while (++loc0 < 28);
      }

    } else {
      {
        Map<int, double>? loc0 = null;
        var95[(((~(10)) >>> (var77--)) & ((-((var127[var43]! ? (true ? -58 : 13) : (var11[var11[-2]!]! << -22)))) << (Int32x4.wwzy as int)))] =         (var173).foo2_Extension1(0);
        var82 ??= var81;
      }
    }    return <String>{var133[    var173.foo2_Extension1(0)]!, (((0.6327892113226045).toString()) * 27), 'He', (var43 ? var149[-55]! : 'wb-x\u2665&g'), var85, 'd'};
  }

  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  IndexError? foo3_Extension2(MapEntry<String, bool>? par1, int par2){
    if (par2 >= 37) {
      return IndexError.withLength(7, 41);
    }    {
      Map<int, bool> loc0 = var143;
      for (int loc1 = 0;loc1 < 38;loc1++){
        var127.forEach((loc2, loc3){
          var189 = MapEntry<String, String>('', 'moP1');
        });
      }
      return IndexError(41, 49, '(', '\u2665\u2665FYJ)X', 5);
    }
    {
      MapEntry<String, int>? loc0 = MapEntry<String, int>('+3anC7\u{1f600}', 23);
      var133.forEach((loc1, loc2){
        var152 = <String,bool>{
          '' : false,
          '0#J\u{1f600}\u2665h' : false
        };
        {
          int loc3 = 1;
          while (--loc3 > 0){
            /*
             * Multi-line
             * comment.
             */
            switch ((-51 >> (19 << (Float32x4.xyzx as int)))){
              case 3351095862: {
                var66 ??= ((!(((Int32x4(26, 21, 35, 12)).flagX))) ? StateError('') : StateError(''));
                break;
              }
              case 3351095868: {
                var104 = <bool>{false, false, true, false, true};
                break;
              }
              default: {
                var36 ??= (((-((var143[loc3]! ? Float32x4(0.7016565458003486, 0.8313091030391476, 0.41661029831978436, 0.5748652903304541) : (Float32x4.splat(0.849472720783281) ?? Float32x4.fromFloat64x2(Float64x2.splat(0.01249708354879786))))))).shuffleMix(Float32x4.fromFloat64x2(new Float64x2(0.33770191493891033, 0.8847251160199816)), (Int32x4.yzzz as int)));
                break;
              }
            }
          }
        }
      });
      return       var75.foo3_Extension2((var43 ? (var143[var19[var13[var23[var15[(~(var77))]!]!]!]!]! ? MapEntry<String, bool>('Q\u{1f600}Zxx\u2665J', true) : par1) : par1), par2 + 1);
    }    return     (var71).foo3_Extension2(par1, par2 + 1);
  }


}

extension fooE4 on Exception {
  ArgumentError foo4_Extension0(Map<bool, String>? par1, Uint8List par2, Set<int> par3, int par4){
    if (par4 >= 40) {
      return ArgumentError.notNull('sRjTw');
    }    /**
     ** Multi-line
     ** documentation comment.
     */
    var135.forEach((loc0, loc1){
      if ((!((!(var127[(((!(var127[var143[-54]!]!)) && (Duration() == var105)) ? (true ? false : true) : false)]!))))) {
        var169 = var169;
      } else {
        {
          int loc2 = 0;
          do {
            var59 = IndexError.withLength(28, 32);
          } while (++loc2 < 42);
        }

      }
    });    return ArgumentError.notNull('');
  }

  @pragma("vm:always-consider-inlining")
  StackOverflowError? foo4_Extension1(){
    {
      int loc0 = 0;
      do {
        /// Single-line documentation comment.
        print(MapEntry<String, bool>('mp', false));
      } while (++loc0 < 37);
    }

    /*
     * Multi-line
     * comment.
     */
    var145.forEach((loc0, loc1){
      try {
        try {
          var56 = (var43 ? RangeError(7) : (false ? var59 : RangeError.range(26, 19, 32, '', 'hq+')));
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          for (int loc2 = 0;loc2 < 17;loc2++){
            var149.forEach((loc3, loc4){
              var175 = var175;
            });
          }
          var93 = Symbol('L+8d#');
        }
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        if (((((Duration() <= ((false ? Duration() : var47) + (-(var47)))) ? (false ? 6442450944 : (~((Float32x4.zxyx as int)))) : (Int32x4.zwyw as int))).isEven)) {
          // Single-line comment.
          var22 = ((((Int64List.fromList(Int16List.fromList(Int32List(43)))).sublist((Int32x4.zzzy as int), var78))).sublist((Int32x4.xyzz as int), (var43 ? var78 : (Duration.millisecondsPerDay as int))));
        } else {
          /// Single-line documentation comment.
          var19[(var139[0.5329519687876373]! ^ var77)] |= ((var77--) >>> loc0);
((<int,String>{
            30 : '!\u{1f600}7',
            18 : '',
            4 : 'mJ@Nx0'
          }).clear());
        }
      } finally {
        throw <String,double>{
          'XR M71' : 0.8385986022455303,
          'SqH#3H' : 0.5163282453458793,
          'DJz\u2665x' : 0.7746395051357847,
          '' : 0.04412063516551146
        };
      }
      return;

    });    return StackOverflowError();
  }


}

mixin class X0 {
  FormatException? fld0_0 = FormatException('', 48, 43);
  AssertionError? fld0_1 = AssertionError(8);
  List<String> fld0_2 = <String>['SVNsoK', 'p\u{1f600}', 'U'];

  @pragma("vm:always-consider-inlining")
  @pragma("vm:entry-point")
  MapEntry<int, bool>? foo0_0(Int8List? par1, Expando<String> par2, int par3){
    if (par3 >= 46) {
      return ((var43 || var151['i\u2665\u2665a']!) ? (((((((false ? 0.7166747953955804 : var113[30]!)).isNegative) ? true : var43) ? (!(true)) : false) || (!((((!(true)) | var151[var85]!) ? (!((null ?? ((false ? (var151[par2[par3]!]! ?       var173.foo2_Extension1(0) : var95[(false ? par3 : 4294967295)]!) : false) ? false : false)))) : false)))) ? var176 : (      var173.foo2_Extension1(0) ? var176 : var176)) : MapEntry<int, bool>(42, false));
    }    // Single-line comment.
    print(<bool>{(true ? (false ? ((var89).moveNext()) : ((!(var43)) | (((((((var25[-6]!).abs() as double) * -73)).isNegative) ? (-(((false ? true : var151[(var127[(false ?? ((var91).isEmpty))]! ? '' : var133[var111[var77]!]!)]!) ? -43 : -18))) : 20) > 20))) : var135[((var35).z as double)]!), ((false ? true :     (var173).foo2_Extension1(0)) ? (bool.fromEnvironment(var85)) : true), var95[((0.38660819635730503 % (-(var81))) ~/ ((!((!((var27 == var189))))) ? (var77 ?? var45) : 35))]!, var95[var77]!, false, true, var151[var85]!});
    {
      int loc0 = 0;
      do {
        var135.forEach((loc1, loc2){
          for (int loc3 = 0;loc3 < 29;loc3++){
            var109 = <String>{'c\u2665I((6'};
          }
          {
            int loc3 = 35;
            while (--loc3 > 0){
              var71 = IntegerDivisionByZeroException();
              var69 = StackOverflowError();
            }
          }
        });
        for (int loc1 in Uint64List.fromList(Int32List.fromList(Int16List.fromList(Uint64List(4))))){
          var72 = FormatException('4', 35, 1);
        }
      } while (++loc0 < 42);
    }
    return (((!(true)) & (true || (!((!((('IkDabA\u{1f600}').isEmpty))))))) ? MapEntry<int, bool>(42, false) : MapEntry<int, bool>(44, false));
  }

@override
  MapEntry<int, int>? call(List<String> par1, int par2, int par3){
    if ((!(true))) {
      // Single-line comment.
      return MapEntry<int, int>(6, 20);
    }
    if (var43) {
      return (((var85).isEmpty) ? MapEntry<int, int>(0, 13) : var180);
    }    return MapEntry<int, int>(41, 3);
  }

  void run() {
    var42 = var41;
    try {
      print(MapEntry<double, String>(0.3920295863202059, 'R'));
((var21).clear());
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      /**
       ** Multi-line
       ** documentation comment.
       */
      var140 = <double,int>{
        0.8827011140250972 : 36,
        0.00474417047595288 : 1
      };
      /// Single-line documentation comment.
      print(Float64x2List(47));
    }
  }
}

extension XE0 on X0 {
  String? foo0_Extension0(UnsupportedError par1, List<String> par2, int par3){
    if (par3 >= 25) {
      return null;
    }    fld0_2 = (    var173.foo2_Extension1(0) ? var101 : (true ? (    var173.foo2_Extension1(0) ? <String>[var85] : (false ? var101 : <String>['\u{1f600}C+', ((var75).toString()), ''])) : <String>[(    (var173).foo2_Extension1(0) ? (var85 + 'SD') : '0g\u{1f600}')]));
((var21).removeRange(var9[(((var83).isCaseSensitive) ? ((0.34283069671357047 <= -77) ? 2 : (~((var77++)))) : var77)]!, var19[(~((var155[var133[true]!]! | var77)))]!));    return (    var173.foo2_Extension1(0) ? 'ER5\u2665eIc' : var86);
  }

  Map<bool, String>? foo0_Extension1(){
((var23).fillRange(var23[(-((var111[49]! ? ((!(false)) ? var77 : -66) : 11)))]!, (Int32x4.zxyw as int), var78));    return <bool,String>{
      true : var149[(~(6442450943))]!,
      (bool.parse((true ? (      var173.foo2_Extension1(0) ? (false ? var85 : fld0_2[-22]!) : var141[var27[var147[var77]!]!]!) : 'R'))) : 'HjM8k',
            (var173).foo2_Extension1(0) : ((var89).string),
      (!(      (var173).foo2_Extension1(0))) : '7YM6WL'
    };
  }

  Set<String> foo0_Extension2(TypeError? par1, RuneIterator? par2, Expando<bool> par3){
    switch ((var77--)){
      case 1910959924: {
        try {
          return <String>{(var133[((var81 + -27) <= 0.6459700885337178)]! + ((((false ? (true ? var17[(~(2147483647))]! : -2147483649) : var77)).toString()) ?? ((((bool.fromEnvironment((var43 ? fld0_2[var21[-37]!]! : (var86 ?? '\u26655+ c')))) ? 'VQFxZ' : var85)).padLeft(45, '')))), ((('6E\u2665').substring((~(38)), -80)) ?? var85), var133[(!(var43))]!};
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          switch ((Float32x4.wyxw as int)){
            case 3893862531: {
              return var109;
              break;
            }
            case 3893862537: {
              var189 = MapEntry<String, String>('n8P', '\u2665OI(6(');
              break;
            }
            case 3893862543: {
              // Single-line comment.
              switch ((Int32x4.wwyy as int)){
                case 1965721916: {
                  var49 = UnimplementedError('nCFN6');
                  break;
                }
                case 1965721918: {
                  var183 = MapEntry<String, bool>('qoQ', true);
                  break;
                }
                case 1965721920: {
                  var46 = ((Float32x4(0.3524804592990307, 0.07668734964479973, 0.7713158077976802, 0.028087092834886196)).y as double);
                  break;
                }
              }
              break;
            }
          }
          {
            int loc0 = 45;
            while (--loc0 > 0){
              var90 = RuneIterator('tiJ1');
              {
                IntegerDivisionByZeroException loc1 = IntegerDivisionByZeroException();
                var190 ??= var189;
              }
            }
          }
        } finally {
          /*
           * Multi-line
           * comment.
           */
          var81 *= (-((true ? 0.2378898205163641 : -31)));
        }
        break;
      }
      case 1910959929: {
        var122 ??= (false ? (var43 ? WeakReference<double>(0.2627877596696213) : WeakReference<double>(0.935891652522344)) : var122);
        break;
      }
      default: {
        var19 = var19;
        break;
      }
    }    return <String>{('0p#' + (SetBase.setToString(<int>{var77, (-((Int32x4.zyxz as int)))}))), 'qW#&Hp', 'R)DIWT'};
  }


}

class X1 extends X0 {
  Uint8ClampedList fld1_0 = Uint8ClampedList.fromList(Int8List(22));
  MapEntry<double, double> fld1_1 = MapEntry<double, double>(0.5042078534253212, 0.7478046672026321);
  Uint16List fld1_2 = Uint16List(0);

  Set<int> foo1_0(Map<bool, String>? par1){
    var139.forEach((loc0, loc1){
      for (int loc2 = 0;loc2 < 15;loc2++){
        try {
          var154 = <String,double>{
            'f!G' : 0.6418612605768775
          };
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          fld1_2 = var15;
        } finally {
((Uint32List.fromList(Int16List(16))).add(-0));
          var114 = Expando<double>('W+');
        }
        var21 = Int64List.fromList(Int8List.fromList(Uint64List.fromList(Int16List.fromList(Uint8ClampedList(46)))));
      }
      /// Single-line documentation comment.
      {
        Endian? loc2 = (Endian.big);
        for (double loc3 in Float64List.fromList(<double>[0.9033800275643501, 0.9364574089572228])){
          {
            int loc4 = 0;
            do {
              print(MapEntry<String, bool>('c9)BG', false));
            } while (++loc4 < 44);
          }

        }
        if (        var173.foo2_Extension1(0)) {
          var103 = <bool>{true, false};
        }
      }
    });
    return <int>{(var143[((-99 ?? (Int32x4.wwxx as int)) ?? (++var77))]! ? ((Int32x4.wxyw as int) >> (Int32x4.zxxz as int)) : (var77--)), (~((-(((!(var43)) ? 9007199254740992 : (2147483648 ?? 5)))))), (--var77),     if ((true || (true ? (var43 ? (bool.fromEnvironment(('U5R' ?? var133[var43]!))) : var95[((-73).toSigned((false ? 31 : -26)) as int)]!) : true)))18,     if (var111[-97]!)var77
    else (-((--var77)))};
  }

@override
  MapEntry<int, int>? call(List<String> par1, int par2, int par3){
    if (par3 >= 32) {
      return MapEntry<int, int>(14, 36);
    }    // Single-line comment.
    var190 = var189;
    /**
     ** Multi-line
     ** documentation comment.
     */
    {
      int loc0 = 0;
      do {
        {
          int loc1 = 0;
          do {
            var136 = <double,bool>{
              var129[(!(((var149).isEmpty)))]! : (Duration() > var47),
              ((true ?               var173.foo2_Extension1(0) : (false ? var151['\u{1f600}']! : var151['00U']!)) ? 0.31217307898389024 : ((!(var43)) ? 0.34297876829093243 : 0.29952644087850844)) : (!(var127[var43]!)),
              0.9322875609694428 : var111[(--var77)]!,
              (tan((-((var43 ? 0.713216091830123 : var137[(tan(var45) as double)]!)))) as double) :               (var173).foo2_Extension1(0)
            };
            if (true) {
              var163 = new MapEntry<bool, int>(false, 10);
              for (int loc2 in ((Int64List(49)).sublist((par2++), -57))){
                // Single-line comment.
                var115 = new Expando<int>('U@FY!08');
              }
            }
          } while (++loc1 < 3);
        }

        var116 = (true ? Expando<int>('0 ') : var116);
      } while (++loc0 < 43);
    }
    return new MapEntry<int, int>(9, 48);
  }

  void run() {
    super.run();
    if (false) {
      var185 = new MapEntry<String, double>('Un5Zq7', 0.4114946827534619);
      for (Int32x4 loc0 in ((Int32x4List(31)).sublist(fld1_2[(true ? (Float32x4.xxzy as int) : (Int8List.bytesPerElement as int))]!, ((((RegExp('fnW8p@#')).isDotAll) ? var78 : 42) ?? (16 ?? (--var77)))))){
        var135 = <double,bool>{
          0.7786067768123374 : true
        };
        var98 = Float32List(20);
      }
    } else {
((var149).clear());
      if ((var44 ?? false)) {
        switch (((var77--) >> (~((Float32x4.xzyw as int))))){
          case 2060926082: {
            var189 = MapEntry<String, String>('K', '');
            break;
          }
          case 2060926085: {
            {
              int loc0 = 0;
              do {
                var119 = var119;
                var44 ??= (((((-(var81)) > (0.5310812628392857 * var81)) ? (atan(var145[var115[loc0]!]!) as double) : var45)).isNegative);
              } while (++loc0 < 43);
            }

            break;
          }
          case 2060926088: {
            var146 = <int,double>{
              29 : 0.4613027000040545,
              7 : 0.9183606108588469,
              -75 : 0.18077136940310368,
              -86 : 0.2692011467131702,
              29 : 0.9404999018874717
            };
            break;
          }
        }
      }
    }
    {
      int loc0 = 0;
      while (--loc0 > 0){
        if ((!((!((!(true))))))) {
          continue;

        }
        var67 = ConcurrentModificationError(14);
      }
    }
  }
}

extension XE1 on X1 {
  @pragma("vm:always-consider-inlining")
  Map<int, int>? foo1_Extension0(ArgumentError? par1, MapEntry<int, bool>? par2){
    try {
(((Uri.parseIPv4Address(var141[0.5152173104553838]!))).insert((var95[var115[2147483647]!]! ? (Int32x4.ywxz as int) : (var77 << var77)), (-(var21[var9[36]!]!))));
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      if (((      var173.foo2_Extension1(0) ? var43 : ((Duration() ~/ (var77--)) > Duration())) ? (('j').isNotEmpty) : ((var85).endsWith((var86 ?? ((var85).padRight(42, 'T'))))))) {
        var17 = var17;
      }
    } finally {
      var143.forEach((loc0, loc1){
        /// Single-line documentation comment.
        var107 = var107;
      });
      for (int loc0 = 0;loc0 < 27;loc0++){
        print(Symbol('\u2665I0G'));
      }
    }
    // Single-line comment.
    var134 = <bool,String>{
      (!((!(var135[(0.7226097870226698 * var45)]!)))) : (Uri.encodeComponent(var117[(      (var173).foo2_Extension1(0) ? 34 : -70)]!))
    };    return <int,int>{
      (true ? (~((Float32x4.xwwy as int))) : (var77++)) : (var77++),
      -15 : (-44 >> -4294967296),
      0 : (Float32x4.yxzw as int),
      (((RegExp('Q)!ZqEI')).isDotAll) ? (Int32x4.yzzz as int) : ((-(-1)) ~/ (-(15)))) : -80,
      (var111[8]! ? (null ?? -58) : var77) : 8,
      var21[var77]! : var147[37]!
    };
  }

  StringBuffer? foo1_Extension1(int par1){
    if (par1 >= 33) {
      return var92;
    }    var113 = Expando<double>('xt\u{1f600}');
    throw ((Runes('z!IE@@Q')).iterator);
  }


}

class X2 with X0 {
  RegExp? fld2_0 = RegExp('P');
  Map<double, int>? fld2_1 = <double,int>{
    0.019826799930357186 : -70
  };
  Map<double, double>? fld2_2 = <double,double>{
    0.8013935288792793 : 0.9580216107814222,
    0.41873577002832796 : 0.053547441737692325,
    0.7597362145794876 : 0.43279359761687697
  };
  Expando<int>? fld2_3 = Expando<int>('');

  @pragma("vm:always-consider-inlining")
  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
  RangeError foo2_0(RuneIterator par1){
    for (double loc0 in ((Float64List.fromList(Float64List(14))).sublist((var77--), -46))){
      throw ((((Float64x2.zero()).max((-(var33[var9[(var155[(('6Aa' ?? var85) * 12)]! >> (Float32x4.zzww as int))]!]!))))).sqrt());
    }    return (    var173.foo2_Extension1(0) ? var59 : var57);
  }

@override
  @pragma("vm:always-consider-inlining")
  @pragma("vm:entry-point")
  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  MapEntry<int, int>? call(List<String> par1, int par2, int par3){
    // Single-line comment.
    {
      int loc0 = 0;
      do {
        break;

      } while (++loc0 < 4);
    }

    switch (((!(((!(var43)) ? (bool.fromEnvironment((var86 ?? var85))) : var43))) ? par2 : (--par3))){
      case 568684825: {
        return var180;
        break;
      }
      case 568684833: {
        var139.forEach((loc0, loc1){
          try {
            var177 = var177;
          } on OutOfMemoryError {
            oom();
          } on StackOverflowError {
            oom();
          } catch (exception, stackTrace) {
            var158 = <String,String>{
              'fq308!A' : 'VmS\u2665bg',
              'fm' : 'eN4ZI(',
              'aNKsRWC' : 'w',
              'aF6v6t\u2665' : 'NN5\u{1f600}d8',
              'ff' : 'b@+ K\u{1f600}',
              '' : 'W1KQ'
            };
            return;

          }
        });
        break;
      }
      case 568684841: {
        var100 = (Uint8List(30) ?? (Uri.parseIPv6Address(('' * 43), (-4294967296 & ((1 & -1) | par2)), (Float32x4.yzzz as int))));
        break;
      }
    }    return MapEntry<int, int>(22, 41);
  }

  void run() {
    super.run();
    print((    (var173).foo2_Extension1(0) ? ((Int8List.fromList(new Int64List(15))).sublist((-73 & (--var77)), -80)) : var7));
    /// Single-line documentation comment.
    switch ((((!((((~(1))).isEven))) ?     var173.foo2_Extension1(0) : ((var149).isEmpty)) ? (var77++) : var77)){
      case 1134260313: {
        var75 = IntegerDivisionByZeroException();
        break;
      }
      case 1134260315: {
        var76 ??= var76;
        break;
      }
      case 1134260317: {
        /**
         ** Multi-line
         ** documentation comment.
         */
        try {
          {
            int loc0 = 28;
            while (--loc0 > 0){
              try {
                var147 = ((((var95[(false ? 18 : -64)]! ? RegExp('') : RegExp('fv3'))).isCaseSensitive) ? var147 : <int,int>{
                  28 : 26,
                  29 : 18,
                  45 : 2,
                  9 : -23
                });
                var112 = Expando<bool>('7v+N');
              } on OutOfMemoryError {
                oom();
              } on StackOverflowError {
                oom();
              } catch (exception, stackTrace) {
                {
                  int loc1 = 35;
                  while (--loc1 > 0){
                    var173 = var173;
                    var25 = Float32List(29);
                  }
                }
              } finally {
                var160 ??= MapEntry<bool, bool>(false, false);
              }
            }
          }
          {
            Float32x4 loc0 = ((((((12).isEven) ? var135[var45]! : ((var85).endsWith('#x'))) ? Float32x4.fromFloat64x2(Float64x2(0.84840416425537, 0.8254713359302708)) : var29[(~(-62))]!) + (false ? var29[2147483649]! : var29[var77]!)) - Float32x4.fromFloat64x2(Float64x2.zero()));
            var185 = MapEntry<String, double>('m\u2665', 0.8682667194428936);
            var80 = null;
          }
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          return;

        }
        break;
      }
    }
  }
}

extension XE2 on X2 {
  RegExp foo2_Extension0(int par1){
    if (par1 >= 25) {
      return RegExp('+r\u2665q');
    }    {
      Map<int, String> loc0 = ((('q' == var105) ? (var47 >= Duration()) : ((!(      (var173).foo2_Extension1(0))) || (      var173.foo2_Extension1(0) ?       var173.foo2_Extension1(0) : var143[-77]!))) ? <int,String>{
        ...<int,String>{
          -15 : var149[((!(false)) ? (Float32x4.ywxz as int) : (-(((!(false)) ? var7[(false ? (-(var77)) : 40)]! : 32))))]!,
          var147[(~(var77))]! : (          var173.foo2_Extension1(0) ? (false ? var133[true]! : var85) : ((var85).substring(var77, 12))),
          var77 : var85,
          (Int32x4.yxyw as int) : (('j\u2665R)EAg').trimRight())
        },
        (-22 ^ (Float32x4.zwwy as int)) : (var149[(true ? 7 : -50)]! + var141[0.16463977670065744]!),
        (~((Float32x4.xwzz as int))) : '227g\u{1f600}0',
        (-(((var77--) & (var95[(true ? -36 : var15[var77]!)]! ? 26 : (Int32x4.xyyz as int))))) : var85
      } : (((<int,String>{
        -97 : (('\u{1f600}e5Af1C').trimRight()),
        var23[var77]! : '!Sio7'
      }).isNotEmpty) ? <int,String>{
        (-(46)) : '59+',
        -37 : (base64Encode((((Uri.parseIPv4Address(var101[(var77++)]!))).sublist((-82 ?? var115[(var77--)]!), (Float32x4.yxyy as int))))),
        (~(var11[(var77 ~/ -96)]!)) : var133[var43]!
      } : <int,String>{
        var77 : var85,
        39 : var133[true]!
      }));
      var101 = <String>[var85, 'OHR\u{1f600}O'];
    }
((var7).clear());    return var83;
  }

  Map<bool, double>? foo2_Extension1(int par1){
    if (par1 >= 45) {
      return ((!((!((      (var173).foo2_Extension1(0) ? (!(((0.3050774516215713).isInfinite))) : ((var45).isFinite)))))) ? var130 : <bool,double>{
        (        var173.foo2_Extension1(0) | (var43 ?         (var173).foo2_Extension1(0) : (!((var47 > (-((Duration() * 0.5684803296197751)))))))) : (var25[(par1 | (Float32x4.xxyx as int))]! - 0.22626612767966237),
        ((var91).isNotEmpty) : 0.8348883840451131,
        ((!(var43)) ^ true) : var45
      });
    }    return <bool,double>{
            (var173).foo2_Extension1(0) : ((((      var173.foo2_Extension1(0) ? var81 : (24 * 1)) > var45) ? ((var83).isUnicode) : var111[-21]!) ? (double.maxFinite as double) : (-((      var173.foo2_Extension1(0) ? 0.9014740672394101 : var153[('s' ?? '@cmoKU ')]!)))),
      ((var101[-75]! == var13) ? ((var91).isNotEmpty) :       (var173).foo2_Extension1(0)) : (var45 % (-(0.31687766325574107))),
            (var173).foo2_Extension1(0) : var45,
            var173.foo2_Extension1(0) : 0.571539235955599,
      (!((      var173.foo2_Extension1(0) ? true : var43))) : var45
    };
  }

  @pragma("vm:never-inline")
  Map<String, String>? foo2_Extension2(Int32x4 par1, Map<String, int>? par2){
    for (bool loc0 in <bool>[false, true, var43,     (var173).foo2_Extension1(0), (('').isNotEmpty), (((((var81 / 0.2069054022761465)).abs() as double)).isInfinite), (Duration() < (-(var47)))]){
      continue;

    }    return <String,String>{
      (null ?? var141[0.6597964608987369]!) : (((!(var135[0.11141280011472121]!)) && (Int64List.fromList(Uint8List(40)) == var27)) ? (var95[4294967295]! ? var85 : '(\u{1f600}') : ((0.3653258715869856).toStringAsPrecision((var77 ~/ var81)))),
      '2OZ7' : var133[var43]!,
      var141[var25[(-(var77))]!]! : var85,
      ((((!(false)) ? (var141[0.6413768865021662]! + var133[true]!) : 'aO#kSB(')).trimRight()) : '8TiIk',
      var85 : 'q!'
    };
  }


}

class X3 with X0 {
  Int32x4 fld3_0 = Int32x4(30, 33, 12, 48);

@pragma('#ZN5')
  Set<String> foo0_Extension2(TypeError? par1, RuneIterator? par2, Expando<bool> par3){
    {
      Set<String> loc0 = var109;
      throw var105;
    }
    {
      int loc0 = 43;
      while (--loc0 > 0){
        for (int loc1 = 0;loc1 < 31;loc1++){
          return (false ? ((!(          var173.foo2_Extension1(0))) ? var109 : <String>{'r\u{1f600}SM1aw', var85, '8k', var85, var85}) : <String>{((base64Encode(Uint8ClampedList(1))) ?? var85), var85});
        }
        print((((<int,String>{
          var77 : '',
          (Float32x4.zzyz as int) : (false ? var85 : '-\u2665 ua3'),
          -14 : var157['i']!,
          (          var173.foo2_Extension1(0) ? (var77++) : 3) : ('r5sqYuM' + 'uS')
        }).isEmpty) ? var165 : MapEntry<bool, String>(false, '')));
      }
    }    return <String>{('m6uO1&' ?? var101[((((var43 ? false : var135[(-((-(var153['\u2665']!))))]!) ? ((-(var47)) ~/ var77) : (true ? var47 : var47)) <= Duration()) ? var77 : (var7[(false ? var11[(~(((-87).modPow(0, var77) as int)))]! : 41)]! ^ -59))]!), var85, ((var95[-94]! ? false : ((var83).hasMatch(((0.8508047352716761).toString())))) ? (((Float32x4.ywxx as int)).toRadixString((27 >> (39 ^ -49)))) : var85), ((true ?     foo0_Extension0(IntegerDivisionByZeroException(), <String>['4qj'], 0) : 'El') ?? ('' + 'aP+k')), var85, 'im#\u2665rJE'};
  }

  @pragma("vm:prefer-inline")
  Set<int> foo3_0(List<bool>? par1, int par2){
    if (par2 >= 38) {
      return <int>{      if (      (var173).foo2_Extension1(0))30
      else       if (false)(false ? 4294967297 : -28), (Float32x4.xwyx as int)};
    }    throw var187;
  }

@override
  @pragma("vm:entry-point")
  MapEntry<int, int>? call(List<String> par1, int par2, int par3){
    if (par3 >= 7) {
      return MapEntry<int, int>(47, 38);
    }    {
      MapEntry<bool, int> loc0 = var163;
      /*
       * Multi-line
       * comment.
       */
      var141.forEach((loc1, loc2){
        switch (var77){
          case 1428379270: {
            switch (var13[23]!){
              case 2575542011: {
                {
                  int loc3 = 0;
                  do {
                    var52 ??= AssertionError(29);
                    var174 = (((!(var43)) ? (!((var47 < var47))) :                     var173.foo2_Extension1(0)) ? MapEntry<double, String>(0.7545444085973655, ')-kEUd') : var173);
                  } while (++loc3 < 16);
                }

                break;
              }
              case 2575542019: {
                for (int loc3 = 0;loc3 < 25;loc3++){
                  return;

                }
                break;
              }
              case 2575542027: {
((RuneIterator.at('DdZOt0g', 34)).reset(3));
                break;
              }
            }
            break;
          }
          case 1428379277: {
            var98 = Float32List(46);
            break;
          }
          default: {
            var1 = var1;
            break;
          }
        }
        var80 ??= null;
      });
      var94 ??= var94;
    }
    var141.forEach((loc0, loc1){
      var41 = (deprecated);
    });    return (true ? MapEntry<int, int>(37, 18) : MapEntry<int, int>(8, 4));
  }

  void run() {
    super.run();
    var147.forEach((loc0, loc1){
      {
        Map<int, int> loc2 = <int,int>{
          -73 : 44,
          8 : -0,
          28 : 0,
          23 : 36,
          4294967297 : -95
        };
        var158 = ((0.35611257967991716 <= (        (var173).foo2_Extension1(0) ? -2147483649 : (-(var45)))) ? <String,String>{
          '3M' : 'FM+(a5',
          'C+G' : 'Q\u{1f600}k-sw',
          '\u2665O3kqu6' : ''
        } : <String,String>{
          'V' : 'E\u{1f600}',
          'Zv#o' : 'r',
          '2JAiA' : 'C8)XG#',
          'h' : '9CM\u{1f600}QVc'
        });
        switch (var13[(++var77)]!){
          case 1913309523: {
            try {
              if (((var89).movePrevious())) {
                {
                  int loc3 = 0;
                  do {
                    var73 = FormatException('2', 3, 24);
                  } while (++loc3 < 11);
                }

                for (int loc3 in var17){
                  throw var149;
                }
              }
            } on OutOfMemoryError {
              oom();
            } on StackOverflowError {
              oom();
            } catch (exception, stackTrace) {
              if ((              var173.foo2_Extension1(0) && ((Int32x4(1, 1, 17, 14)).flagW))) {
                print(var67);
              }
              var95 = <bool>[false, false];
            } finally {
              var164 = var164;
              var120 ??= WeakReference<bool>(false);
            }
            break;
          }
          case 1913309524: {
            var32 = Int32x4List(25);
            break;
          }
          case 1913309525: {
((StringBuffer(35)).writeCharCode(((var44 ?? true) ? 4 : var131[var151['fY73aq']!]!)));
            break;
          }
        }
      }
    });
    print((var43 ? (true ? (((true ? true :     (var173).foo2_Extension1(0)) ? var127[(!(var151[var85]!))]! : false) ? TypeError() : TypeError()) : TypeError()) : (    (var173).foo2_Extension1(0) ? var54 : TypeError())));
  }
}

extension XE3 on X3 {
  @pragma("vm:prefer-inline")
  Deprecated foo3_Extension0(){
    try {
      throw (((!((var151[var85]! ? (((-39 >> var77)).isOdd) : (!(((      var173.foo2_Extension1(0) ? var95[var77]! : var135[var45]!) & ((bool.parse('F\u2665jGWp')) ? (!((!(      (var173).foo2_Extension1(0))))) : true))))))) ? true : ((0.16885445610748195).isNegative)) ? var89 : (((((false ? 'h' : 'w\u{1f600}6S')).runes)).iterator));
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
((((var87).iterator)).reset((((bool.fromEnvironment((false ? var101[(Float32x4.xxyy as int)]! : var85))) ? true : (!(false))) ? (-(-72)) : (-(-34)))));
      var24 = new Uint64List(5);
    }
    {
      Error loc0 = Error();
      switch (var77){
        case 2284916162: {
          {
            int loc1 = 44;
            while (--loc1 > 0){
              // Single-line comment.
((<int,String>{
                var15[(~(-2147483648))]! : '',
                loc1 : 'F3\u2665)Z35'
              }).clear());
            }
          }
          break;
        }
        case 2284916165: {
          var4 ??= (Endian.little);
          break;
        }
        default: {
          var176 = var176;
          break;
        }
      }
    }    return (((var113[21]!).isNaN) ? (deprecated) : Deprecated('9T+#'));
  }

  @pragma("vm:always-consider-inlining")
  MapEntry<double, int>? foo3_Extension1(){
    var116 = new Expando<int>('');    return MapEntry<double, int>(0.6142326743383016, 44);
  }


}

main() {
  try {
    foo0(null, MapEntry<double, bool>(0.8424679706019986, false), Float32List(17), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1((List<int>.empty()), var63, <String,int>{
      '' : 6442450945,
      'w' : 2
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    foo2(var17, new MapEntry<bool, bool>(true, false), (true ? (true ? var46 : (((((false ? var85 : ((!(var143[(++var77)]!)) ? var85 : var85))).endsWith('')) ? var46 : var46) ?? (acos(0.33460629719374213) as double))) : var46), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo2() throws');
  }
  try {
    foo3(IndexError.withLength(48, 35), <bool,int>{
      false : -63,
      true : -49,
      false : -90
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo3() throws');
  }
  try {
    fooE0(var131).foo0_Extension0(<bool,double>{
      true : 0.08572782866623574,
      true : 0.48023049030453524,
      false : 0.053646785958361476,
      true : 0.7468146903661902,
      false : 0.9911674629874136
    }, ((Duration() > var47) ? Symbol('7Z9dwvM') : var94));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var131).foo0_Extension0() throws');
  }
  try {
    (var125).foo1_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var125).foo1_Extension0() throws');
  }
  try {
    (var125).foo1_Extension1(WeakReference<double>(0.07171568564105779));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var125).foo1_Extension1() throws');
  }
  try {
    var125.foo1_Extension2(var161, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var125.foo1_Extension2() throws');
  }
  try {
    (var173).foo2_Extension0(Float32x4.fromFloat64x2(Float64x2(0.5926400848438286, 0.7263722421100627)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var173).foo2_Extension0() throws');
  }
  try {
    var173.foo2_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var173.foo2_Extension1() throws');
  }
  try {
    (var71).foo3_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var71).foo3_Extension0() throws');
  }
  try {
    var73.foo3_Extension1((((((bool.fromEnvironment('rh')) ? (true ? RegExp('fRx!!') : var83) : var83)).isMultiLine) ?? (false ? false : (true ? var43 : var111[(++var77)]!))), <int,int>{
      49 : 35,
      4294967297 : -43
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var73.foo3_Extension1() throws');
  }
  try {
    var73.foo3_Extension2(MapEntry<String, bool>('\u{1f600}\u2665YjTuT', false), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var73.foo3_Extension2() throws');
  }
  try {
    var71.foo4_Extension0(<bool,String>{
      false : '\u{1f600}Ky#'
    }, Uint8List(42), <int>{2147483649, 10, 9, 31, 1}, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var71.foo4_Extension0() throws');
  }
  try {
    (var75).foo4_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var75).foo4_Extension1() throws');
  }

  try {
    X0().foo0_0(Int8List.fromList(Int16List(10)), ((!(((var143[var131[true]!]! ? var95[var77]! : true) ? var43 : true))) ? Expando<String>('\u{1f600}77') : Expando<String>('wIP(X!J')), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0()((<String>['ZJT\u{1f600}'] + <String>['\u2665\u{1f600}Gn', ' \u2665t', '']), (Int32x4.zzyy as int), var77);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    X0().foo0_Extension0(UnimplementedError('WT@XqC\u2665'), <String>['R-d#V'], 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension0 throws');
  }
  try {
    X0().foo0_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension1 throws');
  }
  try {
    X0().foo0_Extension2(((var111[(~((--var77)))]! ? false : true) ? TypeError() : (((RegExp('\u{1f600}CIX1P')).isCaseSensitive) ? TypeError() : TypeError())), ((var87).iterator), var111);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension2 throws');
  }
  try {
    X1().foo1_0((var43 ? <bool,String>{
      false : ''
    } : <bool,String>{
      false : 'qRc\u2665',
      false : 'A &3lVE'
    }));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_0 throws');
  }
  try {
    X1()((<String>['po'] ?? var101), -20, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1() throws');
  }
  try {
    X1().foo1_Extension0(var57, var176);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X1().foo1_Extension0 throws');
  }
  try {
    (X1()).foo1_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X1()).foo1_Extension1 throws');
  }
  try {
    X2().foo2_0(var89);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_0 throws');
  }
  try {
    X2()(var101, var77, (-(var77)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2() throws');
  }
  try {
    XE2(X2()).foo2_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE2(X2()).foo2_Extension0 throws');
  }
  try {
    X2().foo2_Extension1(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X2().foo2_Extension1 throws');
  }
  try {
    XE2(X2()).foo2_Extension2(var37, <String,int>{
      '!R' : 14,
      'h-5m' : -32,
      '0' : 12,
      'a\u2665C' : -17
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('XE2(X2()).foo2_Extension2 throws');
  }
  try {
    X3().foo3_0(<bool>[true, true, false], 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3().foo3_0 throws');
  }
  try {
    X3()(<String>['LZg(\u{1f600}3y'], 1, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3() throws');
  }
  try {
    X3().foo3_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X3().foo3_Extension0 throws');
  }
  try {
    (X3()).foo3_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X3()).foo3_Extension1 throws');
  }
  try {
    X0().foo0_0((Int8List.fromList((Uri.parseIPv6Address(var157[var85]!, -37, 32)))), (((var47 ~/ -0) <= Duration()) ? Expando<String>('YI') : new Expando<String>('hQIx')), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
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