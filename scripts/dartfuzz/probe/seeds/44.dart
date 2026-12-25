// The Dart Project Fuzz Tester (1.101).
// Program generated as:
//   dart dartfuzz.dart --seed 44 --fp --no-ffi --flat
// @dart=3.6

import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:core';
import 'dart:math';
import 'dart:typed_data';

Never oom() { print('@@OOM'); while (true) { throw const OutOfMemoryError(); } }
Uint8ClampedList? var0 = Uint8ClampedList.fromList(Int32List.fromList(Int16List(44)));
Symbol? var1 = Symbol('!4f');
Set<double>? var2 = <double>{0.8164899971849259, 0.5973748811994278, 0.5351218724682849, 0.5904997144828994, 0.5206564574847359};
ConcurrentModificationError? var3 = ConcurrentModificationError(47);
Endian var4 = (Endian.host);
Endian? var5 = (Endian.big);
ByteData var6 = ByteData(7);
ByteData? var7 = ByteData(45);
Int8List var8 = Int8List.fromList(Int8List(3));
Int8List? var9 = Int8List(10);
Uint8List var10 = Uint8List.fromList(new Int32List(46));
Uint8List? var11 = Uint8List(3);
Uint8ClampedList var12 = Uint8ClampedList.fromList(Int64List(38));
Uint8ClampedList? var13 = Uint8ClampedList.fromList(Uint8ClampedList(22));
Int16List var14 = Int16List(26);
Int16List? var15 = Int16List(4);
Uint16List var16 = Uint16List(35);
Uint16List? var17 = Uint16List(12);
Int32List var18 = Int32List.fromList(new Int32List(12));
Int32List? var19 = Int32List.fromList(Uint16List(17));
Uint32List var20 = Uint32List.fromList(Uint8ClampedList(8));
Uint32List? var21 = Uint32List.fromList(Uint32List(24));
Int64List var22 = Int64List.fromList(<int>[-24]);
Int64List? var23 = Int64List(48);
Uint64List var24 = Uint64List.fromList(Uint8ClampedList(5));
Uint64List? var25 = Uint64List.fromList(Uint8List.fromList(Uint8List(35)));
Float32List var26 = Float32List.fromList(<double>[0.29641459920207036]);
Float32List? var27 = Float32List.fromList(Float64List(6));
Float64List var28 = Float64List.fromList(<double>[0.10155750236279182, 0.88763192106264, 0.11725757694129346, 0.7387691446432008, 0.7550806417977445]);
Float64List? var29 = Float64List(22);
Float32x4List var30 = Float32x4List(28);
Float32x4List? var31 = Float32x4List(21);
Int32x4List var32 = Int32x4List(31);
Int32x4List? var33 = Int32x4List(26);
Float64x2List var34 = Float64x2List(9);
Float64x2List? var35 = Float64x2List(46);
Float32x4 var36 = Float32x4.zero();
Float32x4? var37 = Float32x4.fromFloat64x2(Float64x2(0.9723141846857831, 0.3778089589813055));
Int32x4 var38 = Int32x4.bool(true, true, true, false);
Int32x4? var39 = Int32x4.fromFloat32x4Bits(Float32x4(0.8207922938163448, 0.8994536340085755, 0.20664284393755217, 0.2975499057593233));
Float64x2 var40 = Float64x2.fromFloat32x4(Float32x4.splat(0.7041483263680394));
Float64x2? var41 = Float64x2.zero();
Deprecated var42 = Deprecated('eTqIr');
Deprecated? var43 = Deprecated('s');
bool var44 = false;
bool? var45 = false;
double var46 = 0.2638020429077452;
double? var47 = 0.1269104771065147;
Duration var48 = Duration();
Duration? var49 = Duration();
Error var50 = Error();
Error? var51 = Error();
AssertionError var52 = AssertionError(34);
AssertionError? var53 = AssertionError(25);
TypeError var54 = TypeError();
TypeError? var55 = new TypeError();
ArgumentError var56 = ArgumentError.value(32, '8r8', 23);
ArgumentError? var57 = ArgumentError.notNull('w');
RangeError var58 = RangeError.range(0.0415247835345921, 43, 34, '', 'f');
RangeError? var59 = RangeError.value(0.4575126348738042, 'iO\u2665TK37', '');
IndexError var60 = IndexError(27, 42, '', '', 36);
IndexError? var61 = IndexError.withLength(7, 30);
UnsupportedError var62 = UnsupportedError('!jOK\u{1f600}X(');
UnsupportedError? var63 = UnsupportedError('\u{1f600}');
UnimplementedError var64 = UnimplementedError('\u{1f600}a!i');
UnimplementedError? var65 = UnimplementedError('');
StateError var66 = StateError('bZlwd\u2665L');
StateError? var67 = StateError('8T');
ConcurrentModificationError var68 = new ConcurrentModificationError(35);
ConcurrentModificationError? var69 = ConcurrentModificationError(25);
StackOverflowError var70 = StackOverflowError();
StackOverflowError? var71 = StackOverflowError();
Exception var72 = Exception(36);
Exception? var73 = Exception(26);
FormatException var74 = FormatException('KMgW', 9, 37);
FormatException? var75 = FormatException('O', 44, 47);
IntegerDivisionByZeroException var76 = IntegerDivisionByZeroException();
IntegerDivisionByZeroException? var77 = IntegerDivisionByZeroException();
int var78 = 8589934591;
int? var79 = 8;
Null var80 = null;
Null? var81 = null;
num var82 = 8;
num? var83 = 0.2237748432650828;
RegExp var84 = RegExp('');
RegExp? var85 = RegExp('jBrjhY');
String var86 = '8zh#\u2665#';
String? var87 = '\u{1f600}b';
Runes var88 = Runes('5Iis');
Runes? var89 = Runes('&');
RuneIterator var90 = RuneIterator('#p5c');
RuneIterator? var91 = RuneIterator.at('I', 23);
StringBuffer var92 = StringBuffer(47);
StringBuffer? var93 = StringBuffer(41);
Symbol var94 = Symbol('it8');
Symbol? var95 = Symbol('');
List<bool> var96 = <bool>[true, true, true, false, false, true];
List<bool>? var97 = <bool>[true, false, false];
List<double> var98 = Float64List.fromList(Float64List.fromList(<double>[0.37915613612940424]));
List<double>? var99 = Float32List.fromList(Float32List(13));
List<int> var100 = Int16List(2);
List<int>? var101 = Uint8List(33);
List<String> var102 = <String>['', 'T\u2665E', '', 'agTY6N6', '9 fjcN'];
List<String>? var103 = <String>['N', 'qz&B', 'S'];
Set<bool> var104 = <bool>{true, true, false, true, false};
Set<bool>? var105 = <bool>{true, true};
Set<double> var106 = <double>{0.6390209274954342, 0.7944056760909983, 0.2910859543915283, 0.08845918913673756, 0.20201413790842393};
Set<double>? var107 = <double>{0.9536383136882749, 0.7022601415243124, 0.40492661302591937, 0.14266352565314822};
Set<int> var108 = <int>{37, if (false)17
else -71, ...<int>{-66, 48, 9, -47, -11}, if (false)9007199254740992
else 3};
Set<int>? var109 = <int>{for (int loc0 = 0;
loc0 < 12;loc0++)
-4294967296};
Set<String> var110 = <String>{'9f(#', 'Vj\u{1f600}G3', '-G'};
Set<String>? var111 = <String>{'\u{1f600}HI6lz '};
Expando<bool> var112 = Expando<bool>('XmiN)L');
Expando<bool>? var113 = Expando<bool>('-DCQs');
Expando<double> var114 = Expando<double>('f\u{1f600}UaN(');
Expando<double>? var115 = Expando<double>('9J\u2665\u2665s');
Expando<int> var116 = Expando<int>('\u2665#Qi(a');
Expando<int>? var117 = new Expando<int>('l8CR');
Expando<String> var118 = new Expando<String>('y');
Expando<String>? var119 = new Expando<String>('\u{1f600}Zb\u{1f600}PK');
WeakReference<bool> var120 = WeakReference<bool>(false);
WeakReference<bool>? var121 = WeakReference<bool>(false);
WeakReference<double> var122 = WeakReference<double>(0.461489074202745);
WeakReference<double>? var123 = WeakReference<double>(0.0242129346581621);
WeakReference<int> var124 = WeakReference<int>(22);
WeakReference<int>? var125 = WeakReference<int>(3);
WeakReference<String> var126 = WeakReference<String>('\u2665');
WeakReference<String>? var127 = WeakReference<String>('DTsd');
Map<bool, bool> var128 = <bool,bool>{
  false : true,
  false : false,
  false : false
};
Map<bool, bool>? var129 = <bool,bool>{
  true : true,
  false : false,
  false : false,
  false : true
};
Map<bool, double> var130 = <bool,double>{
  false : 0.1283633272531406,
  true : 0.2951091008540109,
  true : 0.6074688881132466
};
Map<bool, double>? var131 = <bool,double>{
  true : 0.46436787659933554
};
Map<bool, int> var132 = <bool,int>{
  false : 21,
  false : -26,
  true : -14,
  false : 40
};
Map<bool, int>? var133 = <bool,int>{
  false : -86,
  true : -78,
  true : 10
};
Map<bool, String> var134 = <bool,String>{
  true : 'ieHIyVi',
  true : ''
};
Map<bool, String>? var135 = <bool,String>{
  false : '7',
  false : 'u7LcDd6',
  true : '3(fc',
  true : 'Gqot@3F',
  false : 'ugef&cu',
  true : '#-vB91W'
};
Map<double, bool> var136 = <double,bool>{
  0.2066530656716784 : false,
  0.41916854999099107 : false,
  0.3444210758603805 : false,
  0.6909506382082221 : false,
  0.49886816931562983 : false
};
Map<double, bool>? var137 = <double,bool>{
  0.9376942201398294 : false,
  0.24980904280571037 : true
};
Map<double, double> var138 = <double,double>{
  0.4352478994608914 : 0.6130076818564256,
  0.5680197068610866 : 0.06802205289702334
};
Map<double, double>? var139 = <double,double>{
  0.00015818019420577034 : 0.5288209729751329,
  0.939633950069281 : 0.4529987133982577,
  0.4843619079054433 : 0.7981317937486028,
  0.511603534802929 : 0.1196512856824491
};
Map<double, int> var140 = <double,int>{
  0.4851480775124396 : 28,
  0.43349859478439 : -20,
  0.9642929232099591 : 16
};
Map<double, int>? var141 = <double,int>{
  0.9004553646620268 : -31,
  0.46441828695262366 : -43,
  0.6505315783943337 : 9
};
Map<double, String> var142 = <double,String>{
  0.26684599470155623 : '',
  0.9650555946580934 : '\u2665Sgdu(I',
  0.3663612803090768 : 'z',
  0.9168632561600268 : 'vZd'
};
Map<double, String>? var143 = <double,String>{
  0.7067797521902919 : '8r\u{1f600}K',
  0.5276530998927883 : 'Td#wvh',
  0.4779978198219752 : '\u2665'
};
Map<int, bool> var144 = <int,bool>{
  -35 : false,
  38 : true
};
Map<int, bool>? var145 = <int,bool>{
  33 : false,
  17 : true,
  -51 : false,
  -88 : false
};
Map<int, double> var146 = <int,double>{
  22 : 0.16546737144627555,
  -4294967295 : 0.03812204293858512,
  -60 : 0.021887844759054143,
  -12 : 0.37658584696526887
};
Map<int, double>? var147 = <int,double>{
  -93 : 0.6974051675294104,
  -51 : 0.06113998535448273,
  -51 : 0.16094128267246632,
  -2147483647 : 0.7798345789677279,
  26 : 0.8607554409845968,
  17 : 0.7126801120671785
};
Map<int, int> var148 = <int,int>{
  38 : 29,
  3 : -44,
  11 : -10,
  -22 : 15
};
Map<int, int>? var149 = <int,int>{
  -30 : 41,
  37 : 42,
  -2147483647 : -7,
  -79 : 12
};
Map<int, String> var150 = <int,String>{
  45 : 'G\u26654k',
  -57 : ' k',
  for (int loc0 = 0;
loc0 < 4;loc0++)
  -28 : 'e\u2665'
};
Map<int, String>? var151 = <int,String>{
  31 : 'CmkPle',
  ...<int,String>{
    -30 : 'e-nT'
  },
  11 : 'J'
};
Map<String, bool> var152 = <String,bool>{
  '9' : true,
  'SgL1hk5' : true,
  'b' : false,
  'LLfsC\u2665' : false,
  '1hTU' : true
};
Map<String, bool>? var153 = <String,bool>{
  'SR-!CM' : true,
  '\u{1f600}j+\u{1f600}ZMt' : false,
  'K\u{1f600}' : true,
  '+\u2665#sG' : false
};
Map<String, double> var154 = <String,double>{
  'Igr' : 0.9669723249287067,
  'NEA(\u{1f600}' : 0.27873098224364,
  '\u2665BcX2' : 0.12100134614927949
};
Map<String, double>? var155 = <String,double>{
  'Nh' : 0.3890398779992281,
  '#mkTvLW' : 0.3295805838079583
};
Map<String, int> var156 = <String,int>{
  '' : -58,
  '\u{1f600}' : -58,
  'w' : 41,
  'x2\u{1f600}G' : 1,
  '' : 8,
  'ySoi' : -7
};
Map<String, int>? var157 = <String,int>{
  '1aF\u26650Z' : 13
};
Map<String, String> var158 = <String,String>{
  'a2a' : 'N',
  'WNLt2\u{1f600}v' : 'Sj0D'
};
Map<String, String>? var159 = <String,String>{
  'k#l' : 'c+DP',
  'ktF90s\u2665' : 'ds3tI',
  'P' : 'M0sqd-r',
  'sGUfl' : '',
  '\u{1f600})b9v\u26659' : ''
};
MapEntry<bool, bool> var160 = MapEntry<bool, bool>(false, false);
MapEntry<bool, bool>? var161 = MapEntry<bool, bool>(false, true);
MapEntry<bool, double> var162 = MapEntry<bool, double>(false, 0.300787627727635);
MapEntry<bool, double>? var163 = MapEntry<bool, double>(true, 0.00604129970742584);
MapEntry<bool, int> var164 = MapEntry<bool, int>(false, 29);
MapEntry<bool, int>? var165 = MapEntry<bool, int>(false, 4);
MapEntry<bool, String> var166 = MapEntry<bool, String>(true, 'S!z\u{1f600}P');
MapEntry<bool, String>? var167 = MapEntry<bool, String>(true, 'SrtQ');
MapEntry<double, bool> var168 = MapEntry<double, bool>(0.3742948449451551, false);
MapEntry<double, bool>? var169 = MapEntry<double, bool>(0.6272274244557472, true);
MapEntry<double, double> var170 = MapEntry<double, double>(0.5401057578166105, 0.938689605699674);
MapEntry<double, double>? var171 = new MapEntry<double, double>(0.4144654095354189, 0.37770070855992555);
MapEntry<double, int> var172 = MapEntry<double, int>(0.3591084982718875, 36);
MapEntry<double, int>? var173 = MapEntry<double, int>(0.4900622319245086, 38);
MapEntry<double, String> var174 = MapEntry<double, String>(0.9821593847761086, 'eS4r\u2665tj');
MapEntry<double, String>? var175 = MapEntry<double, String>(0.585042349741247, 'WXN2');
MapEntry<int, bool> var176 = MapEntry<int, bool>(10, true);
MapEntry<int, bool>? var177 = MapEntry<int, bool>(9, false);
MapEntry<int, double> var178 = MapEntry<int, double>(18, 0.1947293133220629);
MapEntry<int, double>? var179 = MapEntry<int, double>(26, 0.43940895762591103);
MapEntry<int, int> var180 = MapEntry<int, int>(14, 44);
MapEntry<int, int>? var181 = MapEntry<int, int>(13, 39);
MapEntry<int, String> var182 = new MapEntry<int, String>(26, '-6');
MapEntry<int, String>? var183 = new MapEntry<int, String>(41, 'e');
MapEntry<String, bool> var184 = MapEntry<String, bool>('AQ', false);
MapEntry<String, bool>? var185 = MapEntry<String, bool>('2#89)', true);
MapEntry<String, double> var186 = MapEntry<String, double>('9n-PVo\u{1f600}', 0.6323860640010448);
MapEntry<String, double>? var187 = MapEntry<String, double>('mw\u{1f600}B7', 0.7128937470792469);
MapEntry<String, int> var188 = MapEntry<String, int>('', 36);
MapEntry<String, int>? var189 = MapEntry<String, int>('2qe', 1);
MapEntry<String, String> var190 = new MapEntry<String, String>('I\u2665nX(', 'i\u{1f600}f');
MapEntry<String, String>? var191 = MapEntry<String, String>('', 'oJD7v');

Map<bool, double>? foo0(StateError? par1, WeakReference<double> par2, Map<int, String>? par3){
  /*
   * Multi-line
   * comment.
   */
((StringBuffer(4)).writeCharCode((7 << (((new StringBuffer(31)).isNotEmpty) ? var10[(~(var156[var118[39]!]!))]! : (var78++)))));  return <bool,double>{
    false : 0.2268600908694859,
    false : var26[(var112[(true ? var78 : 19)]! ? -80 : (var78++))]!,
    var136[(-((true ? var26[var78]! : (-(0.9607239540606802)))))]! : (0.8441351939396358 * var46),
    (((Duration() >= Duration()) ? (var44 ? true : var128[(true ? var152[var86]! : var44)]!) : true) ? var44 : (!(var144[(var78--)]!))) : ((Float64x2(0.1429356893390894, 0.6920594144532057)).y as double),
    var128[true]! : (0.06898522969120435 ?? (true ? (log2e as double) : 0.6866581945908019))
  };
}

@pragma("vm:never-inline")
ByteData? foo1(Int64List par1, Expando<double>? par2, Map<bool, double> par3, int par4){
  if (par4 >= 36) {
    return new ByteData(24);
  }  switch ((var78--)){
    case 876258861: {
      if (((((var152[var86]! ? new RegExp('Gl8D)X') : var84)).isUnicode) | ((true ? false : var136[var130[var136[var46]!]!]!) ? ((RegExp('d08')).isCaseSensitive) : (!(var44))))) {
        var171 = MapEntry<double, double>(0.010356801907608126, 0.6491503004346119);
      }
      break;
    }
    case 876258869: {
      switch (var16[(~((++var78)))]!){
        case 265554073: {
          /*
           * Multi-line
           * comment.
           */
          if (true) {
            var118 = var118;
          }
          break;
        }
        case 265554080: {
          /**
           ** Multi-line
           ** documentation comment.
           */
((var150).addAll(<int,String>{
            var20[var78]! : var150[-11]!,
            -82 : var86
          }));
          break;
        }
        case 265554087: {
          {
            IndexError loc0 = IndexError.withLength(29, 48);
            {
              int loc1 = 11;
              while (--loc1 > 0){
                var71 ??= StackOverflowError();
                var121 ??= WeakReference<bool>(true);
              }
            }
          }
          break;
        }
      }
      break;
    }
    default: {
      {
        int loc0 = 15;
        while (--loc0 > 0){
          var141 = <double,int>{
            0.556763223190613 : (loc0 >> (--var78)),
            0.3172699560070307 : (~(loc0)),
            var130[(false ? false : false)]! : (~(6442450945)),
            var46 : -98,
            ((-(var28[-1]!)) % (((bool.hasEnvironment('yYV')) ? var82 : 0.19564996789481326) - var78)) : (Int32x4.xzxw as int),
            (double.minPositive as double) : (var112[(Int32x4.yxzx as int)]! ? (var20[(++var78)]! ^ (var44 ? loc0 : 25)) : (Float32x4.zxww as int))
          };
        }
      }
      break;
    }
  }  return ByteData(21);
}

extension fooE0 on bool {
  Map<bool, bool>? foo0_Extension0(WeakReference<bool> par1, WeakReference<String>? par2, int par3){
    if (par3 >= 10) {
      return <bool,bool>{
        (!(var152[var86]!)) : var44,
        true : (var144[(par3++)]! ? var96[-52]! : var128[true]!),
        ((34 + (par3 ?? var46)) <= 8) : false,
        (!(var144[(Int32x4.yyyz as int)]!)) : var44
      };
    }    try {
      var172 = MapEntry<double, int>(0.7271909920398599, 23);
      var128 = ((!(((Duration() ?? Duration()) >= Duration()))) ? <bool,bool>{
        (bool.fromEnvironment((var87 ?? 'ATt+ki'))) : ((var44 ? true : var45) ?? var144[var140[(true ? var154[var86]! : 0.8438639602493401)]!]!),
        (var44 ? (false ? (!((var152['zZEiL3']! ? true : true))) : var44) : (!(((var148[var78]!).isEven)))) : true,
        (!(false)) : (!(var152[(var44 ? var86 : var86)]!)),
        var112[(var78--)]! : true,
        (false & (!(true))) : false,
        false : false
      } : <bool,bool>{
        false : true,
        true : (((RegExp('F3YQ')).isCaseSensitive) ? false : true)
      });
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      for (int loc0 = 0;loc0 < 43;loc0++){
        print((Float64x2(0.40363836370939343, 0.13207638325571736) * (Float64x2(0.7304110838593837, 0.5101210266796653) - var34[(Int32x4.yyxx as int)]!)));
        {
          int loc1 = 0;
          do {
            var165 ??= MapEntry<bool, int>(true, 40);
          } while (++loc1 < 3);
        }

      }
      return <bool,bool>{
        true : (((((0.9743291104383351).truncateToDouble() as double)).isInfinite) ? ((((Float32x4(0.1333509259443314, 0.9516855450240308, 0.37663018180686436, 0.022856415570482458)).lessThanOrEqual(var36))).flagW) : var144[-51]!)
      };
    }    return <bool,bool>{
      ((((StringBuffer(49)).isEmpty) ? var112[34]! : (var112[(~(-85))]! ? var44 : false)) ? (false ? (var82 >= var82) : (false ? var128[((!((bool.hasEnvironment(var118[-82]!)))) ? false : var144[var78]!)]! : true)) : (var82 > (-(0.3892494516338928)))) : false,
      var136[(0.5455598806810162 ?? 0.8011123645996634)]! : true,
      false : true,
      true : true,
      (bool.parse(var86)) : ((!(var44)) ? false : var44),
      ((var84).isMultiLine) : (!((((var78--)).isOdd))),
      var152[var86]! : (!(false))
    };
  }

  MapEntry<int, String>? foo0_Extension1(){
((((true ? false : var44) ? (Uri.parseIPv4Address(((var90).currentAsString))) : <int>[var132[(!(var152[var118[46]!]!))]!, (3 >>> (false ? -55 : var8[var116[-57]!]!)), var78, (--var78), ((++var78) & var8[var78]!)])).removeRange((Int32x4.wyzw as int), (~((-((Float32x4.xwyw as int)))))));    return MapEntry<int, String>(19, 'YFc');
  }


}

extension fooE1 on Float32x4 {
  @pragma("vm:never-inline")
  Set<String> foo1_Extension0(MapEntry<bool, int>? par1, MapEntry<double, int> par2, MapEntry<double, bool>? par3, int par4){
    if (par4 >= 32) {
      return <String>{((true ? var144[((true ? 0.8777297256834508 : var78) ~/ var82)]! : (false ? false : true)) ? ('G' + var86) : 'op3'), var134[(((RegExp('M61')).isDotAll) ? false : true)]!, (((-(var26[(++par4)]!))).toStringAsFixed((par4++)))};
    }    {
      Int64List loc0 = Int64List.fromList(Uint64List.fromList(<int>[var78]));
      var129 = <bool,bool>{
        (!(var144[(Int32x4.ywyy as int)]!)) : (false | (!(((('@').endsWith(var86)) | var44)))),
        (var48 >= (((0.23012786774682747).isFinite) ? Duration() : ((('\u2665\u{1f600}\u{1f600}3B').isEmpty) ? (false ? var48 : Duration()) : ((-(var48)) ~/ (36 >> 17))))) : false
      };
    }
    {
      int loc0 = 14;
      while (--loc0 > 0){
        var142.forEach((loc1, loc2){
          {
            List<bool> loc3 = <bool>[true, true, true, false, true, false, true];
            var113 = Expando<bool>('P7F+r');
            if (var44) {
              // Single-line comment.
              try {
                var126 = var126;
              } on OutOfMemoryError {
                oom();
              } on StackOverflowError {
                oom();
              } catch (exception, stackTrace) {
                var178 = var178;
              }
            } else {
              try {
                /*
                 * Multi-line
                 * comment.
                 */
                var12 = Uint8ClampedList(31);
              } on OutOfMemoryError {
                oom();
              } on StackOverflowError {
                oom();
              } catch (exception, stackTrace) {
                var59 = var60;
              } finally {
                var12 = Uint8ClampedList(19);
              }
            }
          }
          {
            int loc3 = 28;
            while (--loc3 > 0){
              var101 = Uint16List(17);
              loc2 = ((((var86).trimRight()) * 45) * 5);
            }
          }
        });
      }
    }    return <String>{(var118[(~(var18[6]!))]! * 42), var86, ((var66).message)};
  }


}

extension fooE2 on MapEntry<double, bool> {
  WeakReference<double>? foo2_Extension0(Map<double, bool>? par1){
    for (bool loc0 in <bool>[((!(true)) ? var96[(~(2147483647))]! : true), (bool.hasEnvironment(var86)), (!(true)), var44, ((!(((-(var46)) < (((!(false)) & false) ? var46 : 0.21131241268325351)))) ? var44 : (((sqrt2 as double)).isNaN)), true, (!((var44 ? true : var136[(var78 / 44)]!)))]){
      var126 = var126;
    }    return WeakReference<double>(0.9599188670959629);
  }

  Uint8ClampedList? foo2_Extension1(Expando<String> par1, Uint8List par2, Int32x4? par3, int par4){
    if (par4 >= 20) {
      return var0;
    }    {
      int loc0 = 0;
      do {
        if (((!(var144[(-((Int32x4.zxzz as int)))]!)) ? (bool.parse((var86 + var86))) : ((!(true)) ? var44 : ((var130[((((Int32x4.bool(true, false, true, false)).withFlagW(((var108).add(var8[(var78--)]!))))).flagZ)]!).isFinite)))) {
          var96 = <bool>[(bool.hasEnvironment('')), (true ? var44 : ((false ? Duration() : Duration()) <= (-((var48 * 2147483648))))), (var158['']! == <int>[(-(-94)), -93, -18]), false, (((-(-57)) > loc0) ? var112[var148[(0.45796869812181107 ~/ var46)]!]! : false)];
        } else {
          var158.forEach((loc1, loc2){
            /// Single-line documentation comment.
            var100 = Uint64List.fromList(Int64List.fromList(Int16List(36)));
          });
        }
      } while (++loc0 < 17);
    }

    var156.forEach((loc0, loc1){
      throw AssertionError(21);
    });    return ((Uint8ClampedList.fromList(Uint64List(27))).sublist((Float32x4.xxyy as int), (Float32x4.xzwy as int)));
  }

  @pragma("vm:entry-point")
  @pragma("vm:prefer-inline")
@pragma('K')
  int foo2_Extension2(Map<String, String>? par1, Uint64List par2, Expando<double> par3){
    throw var14;
  }


}

extension fooE3 on WeakReference<String> {
  @pragma("vm:prefer-inline")
  ConcurrentModificationError? foo3_Extension0(List<String> par1, int par2){
    if (par2 >= 11) {
      return ConcurrentModificationError(42);
    }    {
      int loc0 = 5;
      while (--loc0 > 0){
        for (int loc1 in ((var16).sublist(((var78--) ^ (++var78)), var79))){
          var132 = (((8).isOdd) ? <bool,int>{
            false : (Int32x4.yxww as int)
          } : <bool,int>{
            var144[            fooE2(var168).foo2_Extension2(<String,String>{
              var86 : 'j\u{1f600}V',
              'vfJ' : ('E6xJ8yv' * 47),
              '' : var86
            }, var24, (var136[(-((-((var78 / 0.22167575806256756)))))]! ? Expando<double>('D\u{1f600}G') : Expando<double>('m')))]! : (var78++),
            var44 : (--loc1),
            true : (DateTime.june as int)
          });
        }
        var90 = var90;
      }
    }
    for (int loc0 = 0;loc0 < 40;loc0++){
      var154.forEach((loc1, loc2){
        return;

      });
      var183 ??= MapEntry<int, String>(44, '4@h');
    }    return ConcurrentModificationError(22);
  }

  StateError foo3_Extension1(List<bool> par1, int par2){
    if (par2 >= 47) {
      return (((      fooE2(var168).foo2_Extension2(<String,String>{
        var86 : var158['']!,
        'HAp' : 'F'
      }, var24, Expando<double>('\u2665PQH'))).isEven) ? StateError('G\u2665VBW') : var66);
    }    print(null);
    var154 = <String,double>{
      var134[(var144[35]! || false)]! : (-(0.9842487886080952)),
      (var134[((!(var44)) ? (!(var44)) : var44)]! + var86) : (-(0.09563697744934352)),
      ((var70).toString()) : (cos(var46) as double),
      var118[(46 ?? (var78--))]! : ((-(var154[var134[var152[var86]!]!]!)) + var82),
      'hiB' : ((((var46).sign as double)).clamp((double.infinity as double), (-((var146[var78]! % 0.005594431347017981)))) as double),
      '\u{1f600}W#' : 0.9504672967981919
    };    return StateError('');
  }


}

extension fooE4 on Uint8ClampedList {
  Float32List foo4_Extension0(){
    if (var44) {
      switch (((true ? 20 : 25) <<       var168.foo2_Extension2(var159, Uint64List.fromList(<int>[var16[(9 >> 13)]!, 44]), Expando<double>('')))){
        case 1332395409: {
          var146.forEach((loc0, loc1){
            switch (6442450945){
              case 3790999656: {
                {
                  int loc2 = 35;
                  while (--loc2 > 0){
                    var163 = var163;
                    /// Single-line documentation comment.
                    var184 = MapEntry<String, bool>('0I\u{1f600}w5Rg', true);
                  }
                }
                break;
              }
              case 3790999658: {
                var83 = var46;
                break;
              }
              case 3790999660: {
                var152.forEach((loc2, loc3){
                  var109 = <int>{                  if (true)                  for (int loc4 = 0;
loc4 < 11;loc4++)
-10,                   for (int loc4 in <int>[                  ...<int>[-15, 4294967296, 34, -41, 11], 14,                   ...<int>[16, -47, 19, 3, -65],                   if (false)-30, -40])
5};
                  var34 = (var44 ? ((((var45 ?? loc3) ? Float64x2List(19) : ((new Float64x2List(34)).sublist(((true ? var44 : var44) ? loc0 : (Int32x4.xxzw as int)), 4)))).sublist((++var78), (var79 ?? var79))) : ((((String.fromCharCode(-37))).endsWith(loc2)) ? Float64x2List(28) : Float64x2List(32)));
                });
                break;
              }
            }
          });
          break;
        }
        case 1332395413: {
          {
            Int8List loc0 = var8;
            var142.forEach((loc1, loc2){
              if (true) {
                var134 = <bool,String>{
                  false : '',
                  true : '\u{1f600}+NvN',
                  true : '5d',
                  false : '43X\u{1f600}\u{1f600}b',
                  false : '6VdKxVb',
                  true : '&T'
                };
                var97 = var97;
              }
              var122 = WeakReference<double>(0.7400137201964366);
            });
            var128.forEach((loc1, loc2){
              try {
                var184 = MapEntry<String, bool>('UCb', true);
                var5 ??= (Endian.big);
              } on OutOfMemoryError {
                oom();
              } on StackOverflowError {
                oom();
              } catch (exception, stackTrace) {
                var167 ??= MapEntry<bool, String>(true, 'leC');
                /*
                 * Multi-line
                 * comment.
                 */
                var149 = <int,int>{
                  -28 : 24,
                  35 : -2147483648,
                  42 : 11
                };
              } finally {
                for (Int32x4 loc3 in var32){
                  var160 = ((((var128[(((var150).isEmpty) ^ (Duration() <= (var49 ?? new Duration())))]! ? (((var86).trimLeft()) ?? 't\u26654D&0') : (var112[-26]! ? 'gXq@+' : (true ? var86 : var86)))).endsWith((true ? ((!((true ?? true))) ? (RegExp.escape((true ? (((e as double)).toStringAsPrecision(29)) : '\u{1f600}v#G'))) : 'yE- ') : var150[(var79 ?? -31)]!))) ? new MapEntry<bool, bool>(true, false) : var160);
                  var183 = MapEntry<int, String>(37, 'CBH-y');
                }
                var48 += var48;
              }
            });
          }
          break;
        }
        case 1332395417: {
          return var26;
          break;
        }
      }
      /*
       * Multi-line
       * comment.
       */
      var39 = var38;
    }    return Float32List(15);
  }

  @pragma("vm:never-inline")
  @pragma("vm:prefer-inline")
  Symbol foo4_Extension1(WeakReference<int> par1, Uint8List? par2, Expando<int>? par3, int par4){
    if (par4 >= 9) {
      return Symbol('bSR');
    }    switch (var148[7]!){
      case 2154159567: {
        try {
          if (var44) {
            var166 = MapEntry<bool, String>(true, '');
          }
          var74 = FormatException('u\u{1f600}E@Fs', 37, 40);
        } on OutOfMemoryError {
          oom();
        } on StackOverflowError {
          oom();
        } catch (exception, stackTrace) {
          throw var118;
        }
        break;
      }
      case 2154159577: {
        for (int loc0 = 0;loc0 < 32;loc0++){
          switch ((Float32x4.wwwz as int)){
            case 2545633625: {
              var115 = (true ? var114 : var114);
              break;
            }
            case 2545633628: {
              var30 = (((((StringBuffer(27)).isEmpty) ?? (var44 || false)) ? true : ((!(false)) ? (!(var44)) : var44)) ? Float32x4List(47) : Float32x4List(46));
              break;
            }
            default: {
              for (int loc1 = 0;loc1 < 45;loc1++){
                var159 = var159;
              }
              break;
            }
          }
          switch ((var44 ? (Float32x4.zzzy as int) : -42)){
            case 3120618322: {
              var130.forEach((loc1, loc2){
                print((<bool>[false, false, false, false, false, false] ?? <bool>[false]));
                var122 = new WeakReference<double>(0.03582447618762852);
              });
              break;
            }
            case 3120618329: {
              return new Symbol('oevUQNd');
              break;
            }
            case 3120618336: {
              var132 = <bool,int>{
                var44 : 6442450945,
                ((var144[((var98 == var86) ? (~(-49)) : loc0)]! ? true : var96[(true ? (var79 ?? -42) : -24)]!) ? (var44 ? true : (true | false)) : ((var146[2147483648]!).isInfinite)) : (~(20)),
                var96[10]! : (++var78)
              };
              break;
            }
          }
        }
        break;
      }
      default: {
        var154.forEach((loc0, loc1){
          print(UnimplementedError('H7R)lFZ'));
        });
        break;
      }
    }    return     (var12).foo4_Extension1((var96[(~(-3))]! ? WeakReference<int>(28) : par1), par2, Expando<int>('+\u26652x4'), par4 + 1);
  }


}

mixin class X0 {
  Expando<bool>? fld0_0 = new Expando<bool>('x');

  Int8List foo0_0(Map<int, double> par1, Expando<bool> par2, Int32x4List? par3){
    if ((!((var78 < var82)))) {
      print(fld0_0);
      for (int loc0 = 0;loc0 < 2;loc0++){
        {
          WeakReference<int> loc1 = WeakReference<int>(36);
          /// Single-line documentation comment.
          print(var42);
        }
        var49 = (Duration() ?? Duration());
      }
    }
    throw ((((false || (!(false))) ? (var44 ^ false) : (!((false ?? var44)))) & var44) ? var184 : var184);
  }

  Float32x4List? foo0_1(Expando<bool>? par1, MapEntry<bool, String>? par2, Map<String, double> par3){
    if (var152[(((var26[var78]!).toStringAsExponential(var79)) ?? var86)]!) {
      var119 ??= var119;
    } else {
      {
        Set<String>? loc0 = <String>{('' * 31), '\u2665x', var134[(((--var78)).isOdd)]!, (((((true ? 0.23208362442058383 : 0.9613800740119899)).isInfinite) ? ((Runes('Xd')).string) : '8ts\u2665Mdc') ?? (var44 ? 'Q5' : var86)), (('\u{1f600}\u2665kQ' ?? var86) + (var150[-9007199254740992]! * 37)), (var44 ? 'wv!vBP' : ((((var118[var78]!).runes)).string)), (Uri.decodeQueryComponent(((var80).toString())))};
        var151 = (((!(((true & false) ? true : var144[-39]!))) ? (false ? var44 : var44) : var152['']!) ? (Map<int, String>.from(var150)) : (Map<int, String>.from(((!(((var84).isCaseSensitive))) ? <int,String>{
          var78 : (var44 ? 'OK\u2665mQPc' : ('' + var86)),
          ((false ? 0.7201586500490101 : 0.7271457655047696) ~/ (var136[var46]! ? -27 : (19 + -70))) : 'c(',
          var78 : var158['']!
        } : <int,String>{
          (-74 << 4) : (('vE').padLeft(2, 'f'))
        }))));
        var6 = var6;
      }
    }    return null;
  }

  @pragma("vm:never-inline")
  MapEntry<int, double>? foo0_2(){
    {
      Int32x4List loc0 = (false ? Int32x4List(27) : ((Int32x4List(47)).sublist((false ? -19 : var78), -15)));
      /// Single-line documentation comment.
      {
        Set<String>? loc1 = <String>{var158[((var90).string)]!, (var112[(false ? (Float32x4.zzww as int) : (-(var78)))]! ? (SetBase.setToString(var108)) : (var86 + (var112[var20[var132[false]!]!]! ? 'eu' : var86))), ((true ? false : ((var78).isEven)) ? ((StackOverflowError()).toString()) : 'AE'), 'yR\u{1f600}\u{1f600}#g\u{1f600}'};
        var153 = (false ? <String,bool>{
          var118[23]! : var144[(Float32x4.yzyx as int)]!
        } : <String,bool>{
          (var112[(var20[(false ? var78 : var148[var78]!)]! >>> var12[var116[var78]!]!)]! ? var150[-8]! : ((((Runes('a')).string) ?? 'J(z') + (Uri.decodeComponent(var86)))) : (true ? var128[(true ? var152[var86]! : var144[var78]!)]! : (((var44 ? (!(((!(var44)) ? var96[(var78 | 10)]! : (!(var152['K\u{1f600}Ne']!))))) : var44) && var44) ? ((RegExp('j05')).hasMatch('kWHz&A-')) : ((var84).isMultiLine))),
          var86 : var44,
          (var144[-17]! ? '\u2665' : var86) : ((-((-(var48)))) > new Duration()),
          (((0.9580968398202319).isNegative) ? '' : var142[var46]!) : true,
          ((RegExp('d')).pattern) : (var128[((var134[var96[          fooE2(var168).foo2_Extension2(<String,String>{
            '+' : var150[33]!
          }, Uint64List(47), (var128[((Int32x4.bool(false, false, false, true)).flagY)]! ? Expando<double>('@NI') : Expando<double>('\u{1f600}l\u{1f600}(NvW')))]!]!).isEmpty)]! & (('L').isNotEmpty)),
          var86 : var136[0.3165225228946652]!
        });
      }
      /**
       ** Multi-line
       ** documentation comment.
       */
      var186 = MapEntry<String, double>('h447', 0.9067008274139129);
    }    return (((-(-46)) >= 0.9745914098102567) ? ((((false ? <int>{var132[var136[var114[var20[(var78 ^ 15)]!]!]!]!} : <int>{(~((Int32x4.xzzy as int))), ((-71 << 20) & var20[28]!)})).add(-39)) ? MapEntry<int, double>(1, 0.058851070398208916) : var179) : new MapEntry<int, double>(48, 0.8907598066918869));
  }

  @pragma("vm:never-inline")
  MapEntry<String, bool>? foo0_3(int par1){
    if (par1 >= 47) {
      return MapEntry<String, bool>('uXw', false);
    }    if (((0.8993188852795009).isNaN)) {
      for (int loc0 = 0;loc0 < 23;loc0++){
        var103 = <String>[var86];
      }
    } else {
      var150.forEach((loc0, loc1){
        var14 = (var44 ? Int16List.fromList(Int8List.fromList(Uint8ClampedList.fromList(Int64List.fromList(Uint32List.fromList(Uint8ClampedList(40)))))) : Int16List.fromList(<int>[-69]));
      });
    }    return MapEntry<String, bool>('BZ\u2665#', true);
  }

@override
  FormatException? call(Int16List? par1, int par2){
    if (par2 >= 25) {
      return FormatException('l', 9, 47);
    }    /*
     * Multi-line
     * comment.
     */
    print(var54);
    /**
     ** Multi-line
     ** documentation comment.
     */
    for (Float64x2 loc0 in Float64x2List(4)){
      var48 *= var78;
    }    return (((!((false ? ((!(var44)) ? false : ((((var40).x as double)).isInfinite)) : (var45 ?? var44)))) ? (((var98[-24]!).isInfinite) ? false : (var44 && ((RegExp('8')).isCaseSensitive))) : ((bool.fromEnvironment((false ? 'n' : ''))) & false)) ? null : FormatException('', 18, 46));
  }

  void run() {
    for (int loc0 = 0;loc0 < 0;loc0++){
      continue;

    }
  }
}

extension XE0 on X0 {
  AssertionError foo0_Extension0(Expando<bool>? par1, int par2){
    if (par2 >= 15) {
      return var52;
    }    {
      int loc0 = 0;
      do {
        {
          int loc1 = 0;
          do {
            /// Single-line documentation comment.
            {
              int loc2 = 11;
              while (--loc2 > 0){
                {
                  AssertionError? loc3 = var53;
                  var6 = ByteData(10);
                }
                // Single-line comment.
                {
                  int loc3 = 34;
                  while (--loc3 > 0){
                    var98 = Float32List(8);
                    print(StackOverflowError());
                  }
                }
              }
            }
            var93 ??= StringBuffer(0);
          } while (++loc1 < 15);
        }

      } while (++loc0 < 33);
    }
    return AssertionError(18);
  }

  @pragma("vm:always-consider-inlining")
  @pragma("vm:prefer-inline")
  bool? foo0_Extension1(Map<bool, double>? par1){
    return false;
  }

  List<bool> foo0_Extension2(int par1){
    if (par1 >= 19) {
      return var96;
    }    print((((RuneIterator('wz')).movePrevious()) ?     foo0_Extension0(var113, 0) : ((true & ((var144[var22[var10[var140[(log10e as double)]!]!]!]! ? (var112[27]! ? var48 : (Duration() * 0.4390690768500517)) : Duration()) >= var48)) ? AssertionError(36) : ((!((!(var144[(6 >>> var156['8x0M']!)]!)))) ? AssertionError(9) : AssertionError(16)))));
    try {
      switch (44){
        case 3037569234: {
          var145 = <int,bool>{
                        fooE2(var168).foo2_Extension2(((!((('gFDivA\u2665').endsWith(((var90).currentAsString))))) ? <String,String>{
              var118[var78]! : (true ? ('SU\u{1f600}' ?? ')Gj(\u{1f600}oh') : 'E4'),
              var86 : 'pt'
            } : var159), ((bool.parse(var158['']!)) ? var24 : var24), Expando<double>('')) : false,
            (22 & var10[var78]!) : (null ?? ((var84).isCaseSensitive)),
            (-((-((-((true ? (Int32x4.xwzx as int) : var20[(true ? (-(            fooE2(var168).foo2_Extension2(<String,String>{
              (var87 ?? 'I') : '-fAM'
            }, Uint64List.fromList(Int16List.fromList(Uint32List.fromList(Uint64List(15)))), Expando<double>('Wm')))) : var78)]!))))))) : true,
            var140[0.6579500287312351]! : (!(var44)),
            (Float32x4.wxzy as int) : (!(var128[((var78).isOdd)]!)),
            (var22[20]! << (~(var78))) : var44,
            (var152[((var66).toString())]! ? var16[(43 >> (16 ^ (--var78)))]! : ((            var168.foo2_Extension2(<String,String>{
              ((var92).toString()) : var86
            }, Uint64List.fromList(Uint64List.fromList(Int64List.fromList(Uint16List.fromList(Int8List.fromList(Uint8List.fromList(<int>[var148[(Float32x4.zwyy as int)]!])))))), var114) & var24[-62]!) >>> 28)) : (var44 ? (var128[false]! ^ var136[(false ? 0.308790649082349 : var46)]!) : false)
          };
          break;
        }
        case 3037569239: {
          var130 = var130;
          break;
        }
        case 3037569244: {
          {
            int loc0 = 0;
            do {
((<int>{var78, 25, -35}).clear());
            } while (++loc0 < 9);
          }

          break;
        }
      }
    } on OutOfMemoryError {
      oom();
    } on StackOverflowError {
      oom();
    } catch (exception, stackTrace) {
      for (int loc0 in var18){
        return var96;
      }
    }    return     foo0_Extension2(par1 + 1);
  }


}

main() {
  try {
    foo0(StateError(''), WeakReference<double>(0.4722291871673914), var151);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo0() throws');
  }
  try {
    foo1(Int64List(38), ((!(var112[0]!)) ? var115 : null), <bool,double>{
      false : 0.8718811194157423,
      true : 0.020019337267539683
    }, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('foo1() throws');
  }
  try {
    fooE0(var44).foo0_Extension0(WeakReference<bool>(false), WeakReference<String>('cl'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE0(var44).foo0_Extension0() throws');
  }
  try {
    var44.foo0_Extension1();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var44.foo0_Extension1() throws');
  }
  try {
    (var36).foo1_Extension0(var165, MapEntry<double, int>(0.24233891713466038, 18), new MapEntry<double, bool>(0.042820233142200514, false), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var36).foo1_Extension0() throws');
  }
  try {
    var168.foo2_Extension0(<double,bool>{
      0.49243469700398934 : true,
      0.008100318234491755 : false,
      0.1216962937692515 : false
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var168.foo2_Extension0() throws');
  }
  try {
    var168.foo2_Extension1(Expando<String>('D1w-'), Uint8List(28), var39, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var168.foo2_Extension1() throws');
  }
  try {
    var168.foo2_Extension2(<String,String>{
      'FG2\u{1f600}' : 'baAc0M',
      '' : 'yP#3r0)',
      'W#Sj71' : 'NGm\u2665q7',
      'RaV8sM' : '\u{1f600}H',
      'TTGA&' : 'tm &(aX'
    }, (Uint64List.fromList((var44 ? (var44 ? Uint8ClampedList.fromList(<int>[1]) : var12) : var22))), new Expando<double>('\u{1f600}aOR'));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var168.foo2_Extension2() throws');
  }
  try {
    var126.foo3_Extension0(<String>['#\u{1f600}!49v-'], 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var126.foo3_Extension0() throws');
  }
  try {
    fooE3(var126).foo3_Extension1(<bool>[false, true, true], 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('fooE3(var126).foo3_Extension1() throws');
  }
  try {
    var12.foo4_Extension0();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var12.foo4_Extension0() throws');
  }
  try {
    (var12).foo4_Extension1(WeakReference<int>(34), (((var84).isDotAll) ? var11 : var11), (false ? var117 : var117), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('(var12).foo4_Extension1() throws');
  }

  try {
    X0().foo0_0(var146, (true ? Expando<bool>('') : ((var136[var46]! ? (((var44 ? var38 : var38)).flagY) : true) ? var112 : Expando<bool>('Wut3k'))), (false ? Int32x4List(15) : Int32x4List(42)));
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_0 throws');
  }
  try {
    X0().foo0_1(Expando<bool>('fI gk!\u2665'), MapEntry<bool, String>(true, '\u{1f600}'), <String,double>{
      '' : 0.5694204742319398,
      'ol\u{1f600}' : 0.9177661261135442,
      'W tC\u{1f600}93' : 0.733300202419735,
      'pbs81z' : 0.11713561543844808
    });
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_1 throws');
  }
  try {
    X0().foo0_2();
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_2 throws');
  }
  try {
    X0().foo0_3(0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_3 throws');
  }
  try {
    X0()(var15, 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0() throws');
  }
  try {
    X0().foo0_Extension0(Expando<bool>('\u{1f600}hF'), 0);
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('X0().foo0_Extension0 throws');
  }
  try {
    X0().foo0_Extension1(var131);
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
  try {
    print('var191: $var191');
  } on OutOfMemoryError {
    oom();
  } on StackOverflowError {
    oom();
  } catch (e, st) {
    print('var191 throws');
  }

}