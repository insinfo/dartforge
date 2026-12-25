// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 17 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Expando<String>? var0 = Expando<String>('roO');
MapEntry<bool, int>? var1 = MapEntry<bool, int>(true, 48);
List<bool>? var2 = <bool>[false, true];
Endian var3 = (Endian.big);
Endian? var4 = (Endian.big);
ByteData var5 = ByteData(36);
ByteData? var6 = ByteData(3);
Int8List var7 = Int8List.fromList(Uint8List.fromList(Uint64List.fromList(new Uint16List(16))));
Int8List? var8 = Int8List.fromList(Uint32List.fromList(Uint8ClampedList.fromList(Int8List.fromList(Uint8ClampedList(46)))));
Uint8List var9 = Uint8List(33);
Uint8List? var10 = Uint8List.fromList(<int>[...<int>[-43, 22], -49, 9007199254740992, -60, if (true)-89
else -87, 27]);
Uint8ClampedList var11 = Uint8ClampedList(39);
Uint8ClampedList? var12 = Uint8ClampedList.fromList(<int>[-38, 12, -80, -43, 15]);
Int16List var13 = Int16List(36);
Int16List? var14 = Int16List(22);
Uint16List var15 = Uint16List.fromList(Int32List(43));
Uint16List? var16 = Uint16List(18);
Int32List var17 = Int32List.fromList(Uint32List(21));
Int32List? var18 = Int32List.fromList(Uint32List.fromList(Uint64List(13)));
Uint32List var19 = Uint32List.fromList(Uint32List.fromList(Uint8ClampedList(5)));
Uint32List? var20 = Uint32List.fromList(Int8List.fromList(Uint16List.fromList(Int64List(23))));
Int64List var21 = new Int64List(25);
Int64List? var22 = Int64List(34);
Uint64List var23 = Uint64List.fromList(Int32List.fromList(Uint32List(32)));
Uint64List? var24 = Uint64List.fromList(Uint8List.fromList(Uint8ClampedList.fromList(Int64List.fromList(Uint8List(35)))));
Float32List var25 = Float32List.fromList(Float64List(2));
Float32List? var26 = Float32List(34);
Float64List var27 = Float64List.fromList(Float32List(30));
Float64List? var28 = Float64List.fromList(Float64List(17));
Float32x4List var29 = Float32x4List(38);
Float32x4List? var30 = Float32x4List(13);
Int32x4List var31 = Int32x4List(49);
Int32x4List? var32 = Int32x4List(4);
Float64x2List var33 = Float64x2List(13);
Float64x2List? var34 = Float64x2List(12);
Float32x4 var35 = Float32x4.splat(0.38105487963115403);
Float32x4? var36 = Float32x4(0.4402432976009897, 0.29812319537055576, 0.2825403645672734, 0.5597355588332625);
Int32x4 var37 = Int32x4(20, 35, 20, 3);
Int32x4? var38 = Int32x4.bool(false, true, false, false);
Float64x2 var39 = Float64x2.zero();
Float64x2? var40 = Float64x2.fromFloat32x4(Float32x4.splat(0.023743462953114136));
Deprecated var41 = new Deprecated('\u{1f600}wZF!');
Deprecated? var42 = Deprecated('7(Yb\u{1f600}&+');
bool var43 = true;
bool? var44 = true;
double var45 = 0.5376492340512683;
double? var46 = 0.7257507042890429;
Duration var47 = Duration();
Duration? var48 = new Duration();
Error var49 = Error();
Error? var50 = Error();
AssertionError var51 = AssertionError(14);
AssertionError? var52 = AssertionError(6);
TypeError var53 = TypeError();
TypeError? var54 = TypeError();
ArgumentError var55 = ArgumentError.value(23, 'F\u{1f600}(8HMK', 48);
ArgumentError? var56 = ArgumentError.value(45, '1X1o\u{1f600}', 45);
RangeError var57 = RangeError.range(0, 41, 10, '\u2665odXi', '6j');
RangeError? var58 = RangeError(0);
IndexError var59 = IndexError.withLength(9, 16);
IndexError? var60 = IndexError.withLength(10, 30);
UnsupportedError var61 = UnsupportedError('B@cz');
UnsupportedError? var62 = UnsupportedError('Dc!BvHI');
UnimplementedError var63 = new UnimplementedError('by\u{1f600}Vc8 ');
UnimplementedError? var64 = UnimplementedError('X\u2665ZU@qd');
StateError var65 = StateError('EtoNQr');
StateError? var66 = StateError('t2po');
ConcurrentModificationError var67 = ConcurrentModificationError(15);
ConcurrentModificationError? var68 = ConcurrentModificationError(7);
StackOverflowError var69 = StackOverflowError();
StackOverflowError? var70 = StackOverflowError();
Exception var71 = Exception(8);
Exception? var72 = Exception(25);
FormatException var73 = FormatException('loHXT', 44, 18);
FormatException? var74 = FormatException('iW\u{1f600}q', 24, 34);
IntegerDivisionByZeroException var75 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var76 = IntegerDivisionByZeroException();
int var77 = 43;
int? var78 = -32;
Null var79 = null;
Null? var80 = null;
num var81 = 15;
num? var82 = 0.5197834443318904;
RegExp var83 = RegExp('M\u{1f600}qdBW');
RegExp? var84 = RegExp('');
String var85 = 'B';
String? var86 = 'w5-\u2665n-r';
Runes var87 = Runes(')yr');
Runes? var88 = Runes('TeH5x');
RuneIterator var89 = RuneIterator('Y');
RuneIterator? var90 = RuneIterator('-dh');
StringBuffer var91 = StringBuffer(17);
StringBuffer? var92 = StringBuffer(36);
Symbol var93 = new Symbol('');
Symbol? var94 = Symbol('\u2665eo-5RY');
List<bool> var95 = <bool>[true];
List<bool>? var96 = <bool>[false, true, true, false];
List<double> var97 = Float32List(4);
List<double>? var98 = Float64List(28);
List<int> var99 = Int64List.fromList(Uint16List(47));
List<int>? var100 = Int8List.fromList(Int8List.fromList(Int8List(23)));
List<String> var101 = <String>['Z', '3'];
List<String>? var102 = <String>['PZ\u2665xLCV', '\u{1f600} TD', 'i', '', 'mKt(of', 'w'];
Set<bool> var103 = <bool>{false, false, true, false};
Set<bool>? var104 = <bool>{true, true};
Set<double> var105 = <double>{0.8761339022661677, 0.5664100229875187, 0.19303492151512625, 0.9990904601785862};
Set<double>? var106 = <double>{0.5273712000284998, 0.9469080325769256};
Set<int> var107 = <int>{-4294967295, -86, -8, -13, -2147483647, -78};
Set<int>? var108 = <int>{...<int>{-14}, -39};
Set<String> var109 = <String>{'C', '', 'rjC'};
Set<String>? var110 = <String>{'I!#j', 'rW', 'w-\u{1f600}AaO'};
Expando<bool> var111 = Expando<bool>('\u{1f600}');
Expando<bool>? var112 = Expando<bool>('5b5HOp');
Expando<double> var113 = Expando<double>('ciM2qT8');
Expando<double>? var114 = Expando<double>('AqezVP');
Expando<int> var115 = Expando<int>('oc-');
Expando<int>? var116 = Expando<int>('!');
Expando<String> var117 = Expando<String>('#Sy');
Expando<String>? var118 = Expando<String>('H');
WeakReference<bool> var119 = WeakReference<bool>(true);
WeakReference<bool>? var120 = WeakReference<bool>(true);
WeakReference<double> var121 = WeakReference<double>(0.5071665142439684);
WeakReference<double>? var122 = WeakReference<double>(0.12137080638616693);
WeakReference<int> var123 = WeakReference<int>(25);
WeakReference<int>? var124 = WeakReference<int>(2);
WeakReference<String> var125 = WeakReference<String>('!');
WeakReference<String>? var126 = WeakReference<String>('ufi');
Map<bool, bool> var127 = <bool,bool>{
  true : true,
  true : false,
  true : false,
  false : false,
  false : true
};
Map<bool, bool>? var128 = <bool,bool>{
  false : false,
  true : false,
  false : false,
  false : true
};
Map<bool, double> var129 = <bool,double>{
  false : 0.41246498437925794,
  true : 0.8569948218083228,
  true : 0.16357698891004557
};
Map<bool, double>? var130 = <bool,double>{
  true : 0.01776517701792335,
  true : 0.13162316187425838,
  false : 0.08004971414560413,
  false : 0.013304081808159451
};
Map<bool, int> var131 = <bool,int>{
  true : -21,
  false : 42
};
Map<bool, int>? var132 = <bool,int>{
  false : -77,
  false : -77,
  true : 21,
  true : 38
};
Map<bool, String> var133 = <bool,String>{
  false : '&KAO',
  true : '4#!',
  true : '\u26656#\u2665p-',
  true : 'F3E+Q'
};
Map<bool, String>? var134 = <bool,String>{
  false : 'H',
  false : '2-F-',
  true : ''
};
Map<double, bool> var135 = <double,bool>{
  0.06824098802976741 : false,
  0.09741757626044145 : true
};
Map<double, bool>? var136 = <double,bool>{
  0.9061597427935297 : false,
  0.7685347727101062 : true,
  0.5359574545854708 : true,
  0.6994246166168554 : false,
  0.3468492166557615 : false
};
Map<double, double> var137 = <double,double>{
  0.9469981358963675 : 0.7606651280408286
};
Map<double, double>? var138 = <double,double>{
  0.5403893056138888 : 0.7150674612830854
};
Map<double, int> var139 = <double,int>{
  0.7404550850827362 : -79,
  0.30104580476269727 : -0,
  0.6871818771403915 : -91
};
Map<double, int>? var140 = <double,int>{
  0.7186596692682024 : 4,
  0.11699590319673014 : -51,
  0.9354559496001911 : 36,
  0.5499129994406334 : -7
};
Map<double, String> var141 = <double,String>{
  0.7436878353718239 : 'Ieh'
};
Map<double, String>? var142 = <double,String>{
  0.03566585754594276 : '',
  0.6982635536115523 : 'zGhKBh'
};
Map<int, bool> var143 = <int,bool>{
  -3 : true,
  -2147483649 : false,
  11 : false,
  36 : true,
  27 : true
};
Map<int, bool>? var144 = <int,bool>{
  -2147483647 : true,
  -91 : false
};
Map<int, double> var145 = <int,double>{
  -13 : 0.1395811801514888,
  -8 : 0.5904572686520889
};
Map<int, double>? var146 = null;
Map<int, int> var147 = <int,int>{
  32 : 33,
  -53 : -27,
  2147483647 : 0,
  -18 : -68,
  -40 : -44,
  38 : -23
};
Map<int, int>? var148 = <int,int>{
  -83 : -29,
  4294967297 : -82,
  13 : 6442450944
};
Map<int, String> var149 = <int,String>{
  if (true)  -25 : '\u{1f600}Ph!NgA',
  for (int loc0 in <int>[-24])
  4294967297 : ''
};
Map<int, String>? var150 = <int,String>{
  4294967297 : '&',
  -87 : '!+V'
};
Map<String, bool> var151 = <String,bool>{
  '' : false,
  '' : false,
  '' : false
};
Map<String, bool>? var152 = <String,bool>{
  'vl' : true,
  '(' : false
};
Map<String, double> var153 = <String,double>{
  '3-U' : 0.4960610842474208,
  'kpq\u2665' : 0.5311720417214107,
  'jE' : 0.09052433626171774,
  '2\u2665oTif' : 0.1652818840030703,
  'jy+KJ' : 0.988572645665124,
  '0dE' : 0.1778583267053696
};
Map<String, double>? var154 = <String,double>{
  'v' : 0.8790706640725909,
  'sv' : 0.43022654617978306,
  '!V1DsWi' : 0.45578750509454047,
  'eyD\u2665 7t' : 0.7671746073719767,
  'je87g' : 0.08001186503827784
};
Map<String, int> var155 = <String,int>{
  'h' : 6442450943,
  'dqQ9q' : 41,
  'uNJ' : -1,
  '13oZQib' : 44
};
Map<String, int>? var156 = <String,int>{
  'N\u2665\u{1f600}oC1p' : 45,
  '' : -68
};
Map<String, String> var157 = <String,String>{
  'JOY&5' : '\u{1f600}\u{1f600}Kx'
};
Map<String, String>? var158 = <String,String>{
  'gtb\u{1f600}' : '',
  'y\u2665' : 'w7n7',
  '' : 'xZV\u2665\u{1f600}B\u2665',
  'J' : ''
};
MapEntry<bool, bool> var159 = MapEntry<bool, bool>(false, true);
MapEntry<bool, bool>? var160 = MapEntry<bool, bool>(false, false);
MapEntry<bool, double> var161 = MapEntry<bool, double>(false, 0.6735627984332034);
MapEntry<bool, double>? var162 = MapEntry<bool, double>(true, 0.7757694762069463);
MapEntry<bool, int> var163 = MapEntry<bool, int>(false, 14);
MapEntry<bool, int>? var164 = MapEntry<bool, int>(true, 15);
MapEntry<bool, String> var165 = MapEntry<bool, String>(false, 'tETiV');
MapEntry<bool, String>? var166 = MapEntry<bool, String>(true, 'rY1');
MapEntry<double, bool> var167 = MapEntry<double, bool>(0.030331984720725624, true);
MapEntry<double, bool>? var168 = MapEntry<double, bool>(0.7112748324486721, false);
MapEntry<double, double> var169 = MapEntry<double, double>(0.8192081296310656, 0.5280177114880941);
MapEntry<double, double>? var170 = MapEntry<double, double>(0.8844690304673063, 0.8857213808078879);
MapEntry<double, int> var171 = MapEntry<double, int>(0.7541651624816578, 2);
MapEntry<double, int>? var172 = MapEntry<double, int>(0.513479500340719, 37);
MapEntry<double, String> var173 = MapEntry<double, String>(0.6581919012977585, 'h\u{1f600}DYO\u{1f600}');
MapEntry<double, String>? var174 = MapEntry<double, String>(0.34089080543642225, 'Ro\u2665');
MapEntry<int, bool> var175 = MapEntry<int, bool>(0, false);
MapEntry<int, bool>? var176 = MapEntry<int, bool>(46, false);
MapEntry<int, double> var177 = MapEntry<int, double>(42, 0.1802723217559803);
MapEntry<int, double>? var178 = MapEntry<int, double>(27, 0.8460121458387108);
MapEntry<int, int> var179 = MapEntry<int, int>(4, 0);
MapEntry<int, int>? var180 = MapEntry<int, int>(35, 34);
MapEntry<int, String> var181 = new MapEntry<int, String>(31, 'vAD9I1');
MapEntry<int, String>? var182 = MapEntry<int, String>(5, 'RElnosf');
MapEntry<String, bool> var183 = MapEntry<String, bool>('I\u2665', false);
MapEntry<String, bool>? var184 = MapEntry<String, bool>('\u{1f600}+Ia8', false);
MapEntry<String, double> var185 = MapEntry<String, double>('h', 0.41375700834387685);
MapEntry<String, double>? var186 = MapEntry<String, double>('-)\u2665Y', 0.9180090014197454);
MapEntry<String, int> var187 = MapEntry<String, int>('2sCD\u2665', 23);
MapEntry<String, int>? var188 = MapEntry<String, int>('Z!0\u2665K', 13);
MapEntry<String, String> var189 = MapEntry<String, String>('', 'M');
MapEntry<String, String>? var190 = MapEntry<String, String>('ri6K', 'z9&');

@pragma("vm:entry-point")
IndexError foo0(){
  var153.forEach((loc0, loc1){
    {
      MapEntry<double, String>? loc2 = MapEntry<double, String>(0.5844380418505011, '');
      if ((true ? (!(true)) : (((!(((var83).isUnicode))) ? (!(var43)) : var43) ? false : ((!(((new RegExp('U')).isUnicode))) ? var127[(var43 || (var95[-64]! ? false : false))]! : (!((((Uri.decodeComponent(var101[-67]!))).isEmpty))))))) {
        var98 = ((var43 ^ var43) ? Float64List.fromList(Float32List.fromList(<double>[0.504243830610683])) : ((null ?? Float64List(3)) + <double>[0.8958199948881761]));
        print((deprecated));
      }
    }
    {
      int loc2 = 22;
      while (--loc2 > 0){
        var91 = StringBuffer(5);
      }
    }
  });  return IndexError(42, 22, 'foFga', '8pZ(Ifi', 46);
}

extension fooE0 on MapEntry<double, int> {
  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
  MapEntry<int, int>? foo0_Extension0(){
((var99).removeRange((~(46)), (Int32x4.yxyz as int)));    return var180;
  }

  ConcurrentModificationError? foo0_Extension1(List<bool>? par1, StateError? par2, TypeError? par3, int par4){
    if (par4 >= 39) {
      return ConcurrentModificationError(3);
    }    try {
      {
        int loc0 = 0;
        do {
          throw var33;
        } while (++loc0 < 47);
      }

      switch ((-(var77))){
        case 238724124: {
          return (false ?           fooE0(var171).foo0_Extension1(<bool>[((bool.hasEnvironment('+FE')) & var43), var43, true], par2, TypeError(), par4 + 1) : ConcurrentModificationError(38));
          break;
        }
        case 238724126: {
          var45 *= var77;
          break;
        }
        case 238724128: {
          var33 = ((new Float64x2List(3)).sublist(((2 % -37) ~/ (-94 % 0.9401666147161961)), (Float32x4.ywyz as int)));
          break;
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      var160 = MapEntry<bool, bool>(false, true);
    }    return ConcurrentModificationError(28);
  }

  @pragma("vm:entry-point")
  Expando<int> foo0_Extension2(Map<bool, double> par1, int par2){
    if (par2 >= 12) {
      return ((((StringBuffer(37)).isEmpty) | (bool.hasEnvironment('c9l '))) ? Expando<int>('') : (var43 ? Expando<int>('vh') : new Expando<int>('R\u{1f600}6F')));
    }    try {
      var50 = ((!(var95[var23[var77]!]!)) ? (false ? Error() : ConcurrentModificationError(4)) : ConcurrentModificationError(7));
      try {
        var15 = ((new Uint16List(30)).sublist((~((Int32x4.wzzw as int))), ((var95[((true ? false : true) ? -40 : var131[true]!)]! ? var43 : ((-(var77)) >= -13)) ? var78 : var78)));
        var113 = Expando<double>('6l');
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        var133.forEach((loc0, loc1){
          var100 = var7;
          {
            int loc2 = 4;
            while (--loc2 > 0){
              break;

            }
          }
        });
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      if ((!((!(((!(var43)) ? (Duration() >= var47) : ((var31[var7[(var111[-4]! ? var77 : 11)]!]!).flagY))))))) {
        if (false) {
          var104 = var104;
        }
      }
      // Single-line comment.
      var137.forEach((loc0, loc1){
        for (int loc2 = 0;loc2 < 26;loc2++){
          {
            int loc3 = 20;
            while (--loc3 > 0){
              var67 = (var151[var157['LJ']!]! ? ConcurrentModificationError(16) : ConcurrentModificationError(28));
            }
          }
        }
      });
    }
    throw <double,String>{
      0.1938432475358275 : (true ? (false ? var85 : var157[var141[0.2023609565038894]!]!) : '(rNWh'),
      (-((true ? (var45 % 0.14279974021803998) : (var43 ? var45 : var45)))) : var85,
      ((0.8584514282592116 ?? (-(var45))) % 17) : 'HP',
      (0.5147576461433839 ?? ((!(true)) ? (-(var137[0.068121745107801]!)) : 0.9212300072308577)) : var85,
      (sin((-(var45))) as double) : 'RcCgN',
      (0.5023466256463736 % var77) : 'dD\u2665ytv',
      (-(((0.38615685711634684 ?? ((((((var85).endsWith('uC')) ? (true ? var145[-75]! : 0.040348378064336) : 0.7220729193417874)).truncateToDouble() as double) % ((-(var45)) - var45))) * 44))) : ((!(((false ? var43 : true) || var43))) ? (((((var91).isEmpty) ? var87 : var87)).string) : 'g')
    };
  }


}

extension fooE1 on Duration {
  Error? foo1_Extension0(WeakReference<int> par1){
    if ((var43 | (((((var43 ? (false ? var77 : var81) : 0.3233166627757027) ?? var45) ?? 43) > var45) || false))) {
      var147.forEach((loc0, loc1){
        {
          int loc2 = 25;
          while (--loc2 > 0){
            return;

          }
        }
        /**
         ** Multi-line
         ** documentation comment.
         */
        var141 = (((bool.fromEnvironment((((((RegExp('&c')).hasMatch('')) ? var181 : new MapEntry<int, String>(27, '+8CX'))).toString()))) ^ ((var45 - (-(var45))) >= (-(var45)))) ? <double,String>{
          0.15937158771667315 : '',
          0.659300560926694 : 'YhPE5',
          0.6974103713026272 : '',
          0.3203348802936993 : '',
          0.5687788635463914 : 'EfPEZY'
        } : <double,String>{
          0.11953970376088152 : 'fOAES\u2665K',
          0.27193070272385256 : '0',
          0.03416055949803076 : 'IPA',
          0.5658770268189279 : 'Mx\u2665k',
          0.26501970168886946 : '\u26651\u2665p'
        });
      });
    } else {
      var131.forEach((loc0, loc1){
        print(new Expando<String>('nJz'));
        throw <bool,double>{
          true : 0.3735985512710658,
          false : 0.5260206009998604
        };
      });
      throw Float64List.fromList(Float64List.fromList(Float64List(49)));
    }
((Uint32List(27)).add((-((var77++)))));    return var51;
  }

  @pragma("vm:entry-point")
  Map<int, String>? foo1_Extension1(Uint64List? par1, Map<bool, bool>? par2, Deprecated? par3){
    var161 = MapEntry<bool, double>(true, 0.30373165529131974);
(((Map<int, String>.of(var149))).clear());    return <int,String>{
      (var17[(var77++)]! >> (Int32x4.xyzx as int)) : 'sg\u{1f600}',
      (RangeError.checkValidRange((Duration.millisecondsPerMinute as int), (var127[var151[((var41).toString())]!]! ? 16 : (Int32x4.wzzz as int)), 0, var86, var86, var86) as int) : 'MP9u8iI'
    };
  }

  @pragma("vm:entry-point")
  RuneIterator? foo1_Extension2(Uint8List par1, int par2){
    if (par2 >= 38) {
      return RuneIterator.at('Bba)', 44);
    }    throw var83;
  }


}

extension fooE2 on Deprecated {
  @pragma("vm:always-consider-inlining")
  @pragma("vm:never-inline")
  WeakReference<String>? foo2_Extension0(int par1){
    if (par1 >= 41) {
      return (var151[('w' * 49)]! ? var126 : ((var43 & true) ? WeakReference<String>('N') : WeakReference<String>('')));
    }    print(MapEntry<double, double>(0.5529716001169424, 0.5329510268938812));
    throw var167;
  }


}

extension fooE3 on Map<bool, bool> {
  IndexError foo3_Extension0(Expando<double> par1, double par2, FormatException par3) => IndexError.withLength(29, 17);


}

extension fooE4 on MapEntry<String, String> {
  @pragma("vm:always-consider-inlining")
  Expando<double>? foo4_Extension0(Exception par1, Set<int> par2){
    for (int loc0 = 0;loc0 < 4;loc0++){
      return var114;
    }    return var114;
  }

  List<String>? foo4_Extension1(){
    var80 = null;    return <String>[(base64UrlEncode((var135[var153['P9p']!]! ? (((<int,String>{
      (-((++var77))) : '#5dpS'
    }).isEmpty) ? Int64List.fromList(Int64List(38)) : (List<int>.filled(24, var155[var85]!))) : (List<int>.empty())))), 'a3', (var86 ?? ((base64Encode(Uint32List(29))) * 8)), var133[(!(var143[var17[var9[0]!]!]!))]!, var85, var117[-29]!];
  }

  @pragma("vm:never-inline")
  UnimplementedError? foo4_Extension2(RuneIterator? par1, Map<int, bool>? par2, Uint8ClampedList par3){
    var31[(false ? (Float32x4.xwxz as int) : ((Int32x4.xxwz as int) & (false ? (~(var77)) : (var151[var85]! ? -28 : (-((true ? (12 & -2) : -2)))))))] -= var31[(++var77)]!;    return var64;
  }


}

mixin class X0 {
  Expando<String>? fld0_0 = Expando<String>('');
  RuneIterator fld0_1 = RuneIterator('MxNF');

  Map<String, int> foo0_0(String par1, int par2){
    if (par2 >= 49) {
      return var155;
    }((var89).reset(var147[var77]!));    return     foo0_0(var85, par2 + 1);
  }

@override
  Uint8ClampedList? call(Float64List par1, double? par2) => ((Uint8ClampedList.fromList(Int8List.fromList(Int16List(32)))).sublist(((++var77) >>> (var43 ? 0 : var17[var77]!)), (Int32x4.zxwz as int)));

  void run() {
    var135.forEach((loc0, loc1){
      var146 = <int,double>{
        44 : 0.5888945521710689,
        6442450944 : 0.7552307503296832,
        -28 : 0.7898666482666773
      };
    });
  }
}

extension XE0 on X0 {
  @pragma("vm:always-consider-inlining")
  UnimplementedError foo0_Extension0(Float32x4List? par1, Expando<bool>? par2, double? par3){
    print(<String,String>{
      var133[((0.6636826928654602).isInfinite)]! : (((var117[16]! * 22)).padLeft(3, '#')),
      'XRSaJn' : var101[-61]!,
      ((((false ^ (var101 == var111)) ? false : true) ^ var43) ? (false ? 'P' : '') : 'Spcmp') : (Uri.decodeComponent('Oo2fa(H')),
      var101[(1 >>> (~((-(25)))))]! : var133[var43]!,
      '\u{1f600}N' : var117[var77]!,
      'rIx' : var101[42]!
    });
    var150 = null;    return UnimplementedError('fF');
  }

  @pragma("vm:always-consider-inlining")
  Map<double, double>? foo0_Extension1(ArgumentError? par1, Null? par2){
    return null;
  }

  @pragma("vm:prefer-inline")
  List<String>? foo0_Extension2(Map<bool, bool>? par1, Float32List? par2, Int16List par3, int par4){
    if (par4 >= 38) {
      return (true ? <String>[var117[(var77--)]!, (((true ? var65 : StateError('9(cU'))).toString()), var141[var45]!, ((0.24652896345720976).toString()), ((var157[var85]!).toUpperCase())] : ((false ? var102 : var102) ?? <String>[var101[(~(var139[var137[var129[var43]!]!]!))]!, (var43 ? (var86 ?? var85) : var85), '']));
    }    if ((false | (bool.hasEnvironment('Z')))) {
      try {
        var70 ??= StackOverflowError();
      } on OutOfMemoryError {
        oom();
      } on StackOverflowError {
        oom();
      } catch (exception, stackTrace) {
        /// Single-line documentation comment.
        var101 = <String>[var85, (var86 ?? var85), var117[var77]!, ((Uri.encodeComponent(((IntegerDivisionByZeroException()).toString()))) + (String.fromEnvironment(var85))), (false ? var85 : ('G6Y' + var133[var43]!))];
        throw new Expando<bool>('BT!');
      }
    } else {
      var136 = <double,bool>{
        0.3144412381373446 : var43,
        var45 : false
      };
      switch ((((true ? 46 : var45) * 4294967295) ~/ (((true | true) ? var43 : false) ? (-(0.7867309963044373)) : 23))){
        case 2759597324: {
          /**
           ** Multi-line
           ** documentation comment.
           */
          {
            int loc0 = 0;
            do {
              var130 = (var111[var11[var131[var43]!]!]! ? <bool,double>{
                ((-((var47 + var47))) < Duration()) : (((var95[loc0]! ? (var77++) : ((false ? 20 : -25) ?? ((~(var21[var9[-39]!]!)) & -46)))).truncateToDouble() as double)
              } : <bool,double>{
                (true | true) : (var97[(~(var17[41]!))]! * 0.4618427319106262),
                var43 : (true ? ((0.17674706796329975).truncateToDouble() as double) : 0.20973716593082847),
                (!(((Int32x4(29, 33, 12, 26)).flagW))) : var45,
                (!((var81 >= 0.21643662322917878))) : var45
              });
            } while (++loc0 < 31);
          }

          break;
        }
        case 2759597333: {
          var157.forEach((loc0, loc1){
            return;

          });
          break;
        }
        default: {
          var69 = var69;
          break;
        }
      }
    }    return <String>[var85, var85, ('UC&' ?? ((var101[1]!).padLeft(44, ''))), (('').padLeft(21, '')), '\u2665LEf8X'];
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
    var171.foo0_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var171.foo0_Extension0() throws');
  }
  try {
    var171.foo0_Extension1(var2, ((var43 ? (Duration() > var47) : var95[-60]!) ? StateError('HDm') : StateError('')), (var43 ? var54 : TypeError()), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var171.foo0_Extension1() throws');
  }
  try {
    fooE0(var171).foo0_Extension2((var43 ? <bool,double>{
      false : 0.6074970520517929
    } : <bool,double>{
      true : 0.0723832507131783
    }), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var171).foo0_Extension2() throws');
  }
  try {
    var47.foo1_Extension0(var123);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var47.foo1_Extension0() throws');
  }
  try {
    fooE1(var47).foo1_Extension1((var143[var21[-44]!]! ? var24 : Uint64List.fromList(Int64List.fromList(Uint8ClampedList(44)))), ((var43 & var111[-99]!) ? <bool,bool>{
      true : true,
      true : true,
      false : false,
      true : true
    } : var128), var42);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE1(var47).foo1_Extension1() throws');
  }
  try {
    var47.foo1_Extension2(var9, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var47.foo1_Extension2() throws');
  }
  try {
    (var41).foo2_Extension0(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var41).foo2_Extension0() throws');
  }
  try {
    var127.foo3_Extension0(var113, var145[(~(12))]!, var73);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var127.foo3_Extension0() throws');
  }
  try {
    var189.foo4_Extension0((((var45).isFinite) ? FormatException('FKU', 36, 27) : Exception(20)), <int>{32});
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var189.foo4_Extension0() throws');
  }
  try {
    var189.foo4_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var189.foo4_Extension1() throws');
  }
  try {
    (var189).foo4_Extension2(((Runes('H')).iterator), <int,bool>{
      -4294967295 : false,
      48 : false
    }, (Uint8ClampedList.fromList(var19)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var189).foo4_Extension2() throws');
  }

  try {
    X0().foo0_0(((var101[(Int32x4.ywwz as int)]!).padRight(39, '\u2665')), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0()(var27, 0.8486353895574585);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    X0().foo0_Extension0(((var29).sublist((var43 ? -40 : -2147483648), ((!((var43 ? var151['i']! : var127[false]!))) ? 5 : var78))), Expando<bool>('XC2G&@I'), (0.23861432197846633 ?? (var46 ?? var46)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension0 throws');
  }
  try {
    (X0()).foo0_Extension1(var55, null);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(X0()).foo0_Extension1 throws');
  }
  try {
    (X0()).foo0_Extension2(var128, var26, var13, 0);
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