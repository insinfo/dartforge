// Local constants that name the one before them twice, read by a constant that does not see
// their variables: 30 lines, and 2^29 or 3^29 ways to the first one. Two long constants that
// differ in one leaf stay different, and two equal ones are the same object.
class P {
  const P(this.a, this.b);
  final Object? a, b;
}

const topA = -1;
const topB = topA + 0;
const topC = topB + 0;
const topList = [topC];

const dynamic topOff = false;
const topFew0 = <Object>[];
const topFew1 = <Object>[if (topOff) 0, ...topFew0, ...topFew0];
const topFew2 = <Object>[if (topOff) 0, ...topFew1, ...topFew1];
const topFew3 = <Object>[if (topOff) 0, ...topFew2, ...topFew2];
const topFew4 = <Object>[if (topOff) 0, ...topFew3, ...topFew3];
const topFew5 = <Object>[if (topOff) 0, ...topFew4, ...topFew4];
const topFew6 = <Object>[if (topOff) 0, ...topFew5, ...topFew5];
const topFew7 = <Object>[if (topOff) 0, ...topFew6, ...topFew6];
const topFew8 = <Object>[if (topOff) 0, ...topFew7, ...topFew7];
const topFew9 = <Object>[if (topOff) 0, ...topFew8, ...topFew8];
const topFew10 = <Object>[if (topOff) 0, ...topFew9, ...topFew9];
const topFew11 = <Object>[if (topOff) 0, ...topFew10, ...topFew10];
const topFew12 = <Object>[if (topOff) 0, ...topFew11, ...topFew11];
const topFew13 = <Object>[if (topOff) 0, ...topFew12, ...topFew12];
const topFew14 = <Object>[if (topOff) 0, ...topFew13, ...topFew13];
const topFew15 = <Object>[if (topOff) 0, ...topFew14, ...topFew14];
const topFew16 = <Object>[if (topOff) 0, ...topFew15, ...topFew15];
const topFew17 = <Object>[if (topOff) 0, ...topFew16, ...topFew16];
const topFew18 = <Object>[if (topOff) 0, ...topFew17, ...topFew17];
const topFew19 = <Object>[if (topOff) 0, ...topFew18, ...topFew18];
const topFew20 = <Object>[if (topOff) 0, ...topFew19, ...topFew19];
const topFew21 = <Object>[if (topOff) 0, ...topFew20, ...topFew20];
const topFew22 = <Object>[if (topOff) 0, ...topFew21, ...topFew21];
const topFew23 = <Object>[if (topOff) 0, ...topFew22, ...topFew22];
const topFew24 = <Object>[if (topOff) 0, ...topFew23, ...topFew23];
const topFew25 = <Object>[if (topOff) 0, ...topFew24, ...topFew24];
const topFew26 = <Object>[if (topOff) 0, ...topFew25, ...topFew25];
const topFew27 = <Object>[if (topOff) 0, ...topFew26, ...topFew26];
const topFew28 = <Object>[if (topOff) 0, ...topFew27, ...topFew27];
const topFew29 = <Object>[if (topOff) 0, ...topFew28, ...topFew28];

void numbers() {
  const sum0 = 1;
  const half0 = 0.5;
  const yes0 = true;
  const sum1 = sum0 + sum0 - sum0;
  const sum2 = sum1 + sum1 - sum1;
  const sum3 = sum2 + sum2 - sum2;
  const sum4 = sum3 + sum3 - sum3;
  const sum5 = sum4 + sum4 - sum4;
  const sum6 = sum5 + sum5 - sum5;
  const sum7 = sum6 + sum6 - sum6;
  const sum8 = sum7 + sum7 - sum7;
  const sum9 = sum8 + sum8 - sum8;
  const sum10 = sum9 + sum9 - sum9;
  const sum11 = sum10 + sum10 - sum10;
  const sum12 = sum11 + sum11 - sum11;
  const sum13 = sum12 + sum12 - sum12;
  const sum14 = sum13 + sum13 - sum13;
  const sum15 = sum14 + sum14 - sum14;
  const sum16 = sum15 + sum15 - sum15;
  const sum17 = sum16 + sum16 - sum16;
  const sum18 = sum17 + sum17 - sum17;
  const sum19 = sum18 + sum18 - sum18;
  const sum20 = sum19 + sum19 - sum19;
  const sum21 = sum20 + sum20 - sum20;
  const sum22 = sum21 + sum21 - sum21;
  const sum23 = sum22 + sum22 - sum22;
  const sum24 = sum23 + sum23 - sum23;
  const sum25 = sum24 + sum24 - sum24;
  const sum26 = sum25 + sum25 - sum25;
  const sum27 = sum26 + sum26 - sum26;
  const sum28 = sum27 + sum27 - sum27;
  const sum29 = sum28 + sum28 - sum28;
  const half1 = half0 + half0 - half0;
  const half2 = half1 + half1 - half1;
  const half3 = half2 + half2 - half2;
  const half4 = half3 + half3 - half3;
  const half5 = half4 + half4 - half4;
  const half6 = half5 + half5 - half5;
  const half7 = half6 + half6 - half6;
  const half8 = half7 + half7 - half7;
  const half9 = half8 + half8 - half8;
  const half10 = half9 + half9 - half9;
  const half11 = half10 + half10 - half10;
  const half12 = half11 + half11 - half11;
  const half13 = half12 + half12 - half12;
  const half14 = half13 + half13 - half13;
  const half15 = half14 + half14 - half14;
  const half16 = half15 + half15 - half15;
  const half17 = half16 + half16 - half16;
  const half18 = half17 + half17 - half17;
  const half19 = half18 + half18 - half18;
  const half20 = half19 + half19 - half19;
  const half21 = half20 + half20 - half20;
  const half22 = half21 + half21 - half21;
  const half23 = half22 + half22 - half22;
  const half24 = half23 + half23 - half23;
  const half25 = half24 + half24 - half24;
  const half26 = half25 + half25 - half25;
  const half27 = half26 + half26 - half26;
  const half28 = half27 + half27 - half27;
  const half29 = half28 + half28 - half28;
  const yes1 = yes0 && yes0;
  const yes2 = yes1 && yes1;
  const yes3 = yes2 && yes2;
  const yes4 = yes3 && yes3;
  const yes5 = yes4 && yes4;
  const yes6 = yes5 && yes5;
  const yes7 = yes6 && yes6;
  const yes8 = yes7 && yes7;
  const yes9 = yes8 && yes8;
  const yes10 = yes9 && yes9;
  const yes11 = yes10 && yes10;
  const yes12 = yes11 && yes11;
  const yes13 = yes12 && yes12;
  const yes14 = yes13 && yes13;
  const yes15 = yes14 && yes14;
  const yes16 = yes15 && yes15;
  const yes17 = yes16 && yes16;
  const yes18 = yes17 && yes17;
  const yes19 = yes18 && yes18;
  const yes20 = yes19 && yes19;
  const yes21 = yes20 && yes20;
  const yes22 = yes21 && yes21;
  const yes23 = yes22 && yes22;
  const yes24 = yes23 && yes23;
  const yes25 = yes24 && yes24;
  const yes26 = yes25 && yes25;
  const yes27 = yes26 && yes26;
  const yes28 = yes27 && yes27;
  const yes29 = yes28 && yes28;
  print(const <Object>[sum29, half29, yes29, -sum29, !yes29]);
  print(const <int>[if (yes29) 7 else 8]);
  List<Object> inner() => const <Object>[sum29, half29, yes29];
  print(inner());
}

void crossed() {
  const a0 = P(1, 2), b0 = P(2, 1);
  const c0 = <Object>[1], d0 = <Object>[2];
  const a1 = P(a0, b0), b1 = P(b0, a0);
  const a2 = P(a1, b1), b2 = P(b1, a1);
  const a3 = P(a2, b2), b3 = P(b2, a2);
  const a4 = P(a3, b3), b4 = P(b3, a3);
  const a5 = P(a4, b4), b5 = P(b4, a4);
  const a6 = P(a5, b5), b6 = P(b5, a5);
  const a7 = P(a6, b6), b7 = P(b6, a6);
  const a8 = P(a7, b7), b8 = P(b7, a7);
  const a9 = P(a8, b8), b9 = P(b8, a8);
  const a10 = P(a9, b9), b10 = P(b9, a9);
  const a11 = P(a10, b10), b11 = P(b10, a10);
  const a12 = P(a11, b11), b12 = P(b11, a11);
  const a13 = P(a12, b12), b13 = P(b12, a12);
  const a14 = P(a13, b13), b14 = P(b13, a13);
  const a15 = P(a14, b14), b15 = P(b14, a14);
  const a16 = P(a15, b15), b16 = P(b15, a15);
  const a17 = P(a16, b16), b17 = P(b16, a16);
  const a18 = P(a17, b17), b18 = P(b17, a17);
  const a19 = P(a18, b18), b19 = P(b18, a18);
  const a20 = P(a19, b19), b20 = P(b19, a19);
  const a21 = P(a20, b20), b21 = P(b20, a20);
  const a22 = P(a21, b21), b22 = P(b21, a21);
  const a23 = P(a22, b22), b23 = P(b22, a22);
  const a24 = P(a23, b23), b24 = P(b23, a23);
  const a25 = P(a24, b24), b25 = P(b24, a24);
  const a26 = P(a25, b25), b26 = P(b25, a25);
  const a27 = P(a26, b26), b27 = P(b26, a26);
  const a28 = P(a27, b27), b28 = P(b27, a27);
  const a29 = P(a28, b28), b29 = P(b28, a28);
  const c1 = <Object>[c0, d0], d1 = <Object>[d0, c0];
  const c2 = <Object>[c1, d1], d2 = <Object>[d1, c1];
  const c3 = <Object>[c2, d2], d3 = <Object>[d2, c2];
  const c4 = <Object>[c3, d3], d4 = <Object>[d3, c3];
  const c5 = <Object>[c4, d4], d5 = <Object>[d4, c4];
  const c6 = <Object>[c5, d5], d6 = <Object>[d5, c5];
  const c7 = <Object>[c6, d6], d7 = <Object>[d6, c6];
  const c8 = <Object>[c7, d7], d8 = <Object>[d7, c7];
  const c9 = <Object>[c8, d8], d9 = <Object>[d8, c8];
  const c10 = <Object>[c9, d9], d10 = <Object>[d9, c9];
  const c11 = <Object>[c10, d10], d11 = <Object>[d10, c10];
  const c12 = <Object>[c11, d11], d12 = <Object>[d11, c11];
  const c13 = <Object>[c12, d12], d13 = <Object>[d12, c12];
  const c14 = <Object>[c13, d13], d14 = <Object>[d13, c13];
  const c15 = <Object>[c14, d14], d15 = <Object>[d14, c14];
  const c16 = <Object>[c15, d15], d16 = <Object>[d15, c15];
  const c17 = <Object>[c16, d16], d17 = <Object>[d16, c16];
  const c18 = <Object>[c17, d17], d18 = <Object>[d17, c17];
  const c19 = <Object>[c18, d18], d19 = <Object>[d18, c18];
  const c20 = <Object>[c19, d19], d20 = <Object>[d19, c19];
  const c21 = <Object>[c20, d20], d21 = <Object>[d20, c20];
  const c22 = <Object>[c21, d21], d22 = <Object>[d21, c21];
  const c23 = <Object>[c22, d22], d23 = <Object>[d22, c22];
  const c24 = <Object>[c23, d23], d24 = <Object>[d23, c23];
  const c25 = <Object>[c24, d24], d25 = <Object>[d24, c24];
  const c26 = <Object>[c25, d25], d26 = <Object>[d25, c25];
  const c27 = <Object>[c26, d26], d27 = <Object>[d26, c26];
  const c28 = <Object>[c27, d27], d28 = <Object>[d27, c27];
  const c29 = <Object>[c28, d28], d29 = <Object>[d28, c28];
  print([
    identical(a29, b29),
    identical(a29, const P(a28, b28)),
    identical(b29.a, a29.b),
    identical(c29, d29),
    identical(c29, const <Object>[c28, d28]),
    identical(c29[0], d29[1]),
  ]);
}

void spreads() {
  const none0 = <Object>[];
  const noMap0 = <Object, Object>{};
  const none1 = <Object>[...none0, ...none0];
  const none2 = <Object>[...none1, ...none1];
  const none3 = <Object>[...none2, ...none2];
  const none4 = <Object>[...none3, ...none3];
  const none5 = <Object>[...none4, ...none4];
  const none6 = <Object>[...none5, ...none5];
  const none7 = <Object>[...none6, ...none6];
  const none8 = <Object>[...none7, ...none7];
  const none9 = <Object>[...none8, ...none8];
  const none10 = <Object>[...none9, ...none9];
  const none11 = <Object>[...none10, ...none10];
  const none12 = <Object>[...none11, ...none11];
  const none13 = <Object>[...none12, ...none12];
  const none14 = <Object>[...none13, ...none13];
  const none15 = <Object>[...none14, ...none14];
  const none16 = <Object>[...none15, ...none15];
  const none17 = <Object>[...none16, ...none16];
  const none18 = <Object>[...none17, ...none17];
  const none19 = <Object>[...none18, ...none18];
  const none20 = <Object>[...none19, ...none19];
  const none21 = <Object>[...none20, ...none20];
  const none22 = <Object>[...none21, ...none21];
  const none23 = <Object>[...none22, ...none22];
  const none24 = <Object>[...none23, ...none23];
  const none25 = <Object>[...none24, ...none24];
  const none26 = <Object>[...none25, ...none25];
  const none27 = <Object>[...none26, ...none26];
  const none28 = <Object>[...none27, ...none27];
  const none29 = <Object>[...none28, ...none28];
  const noMap1 = <Object, Object>{...noMap0, ...noMap0};
  const noMap2 = <Object, Object>{...noMap1, ...noMap1};
  const noMap3 = <Object, Object>{...noMap2, ...noMap2};
  const noMap4 = <Object, Object>{...noMap3, ...noMap3};
  const noMap5 = <Object, Object>{...noMap4, ...noMap4};
  const noMap6 = <Object, Object>{...noMap5, ...noMap5};
  const noMap7 = <Object, Object>{...noMap6, ...noMap6};
  const noMap8 = <Object, Object>{...noMap7, ...noMap7};
  const noMap9 = <Object, Object>{...noMap8, ...noMap8};
  const noMap10 = <Object, Object>{...noMap9, ...noMap9};
  const noMap11 = <Object, Object>{...noMap10, ...noMap10};
  const noMap12 = <Object, Object>{...noMap11, ...noMap11};
  const noMap13 = <Object, Object>{...noMap12, ...noMap12};
  const noMap14 = <Object, Object>{...noMap13, ...noMap13};
  const noMap15 = <Object, Object>{...noMap14, ...noMap14};
  const noMap16 = <Object, Object>{...noMap15, ...noMap15};
  const noMap17 = <Object, Object>{...noMap16, ...noMap16};
  const noMap18 = <Object, Object>{...noMap17, ...noMap17};
  const noMap19 = <Object, Object>{...noMap18, ...noMap18};
  const noMap20 = <Object, Object>{...noMap19, ...noMap19};
  const noMap21 = <Object, Object>{...noMap20, ...noMap20};
  const noMap22 = <Object, Object>{...noMap21, ...noMap21};
  const noMap23 = <Object, Object>{...noMap22, ...noMap22};
  const noMap24 = <Object, Object>{...noMap23, ...noMap23};
  const noMap25 = <Object, Object>{...noMap24, ...noMap24};
  const noMap26 = <Object, Object>{...noMap25, ...noMap25};
  const noMap27 = <Object, Object>{...noMap26, ...noMap26};
  const noMap28 = <Object, Object>{...noMap27, ...noMap27};
  const noMap29 = <Object, Object>{...noMap28, ...noMap28};
  print([
    identical(none29, const <Object>[]),
    identical(noMap29, const <Object, Object>{}),
    identical(const <Object>[...none29, 1, ...none29], const <Object>[1]),
  ]);
}

void leaves() {
  const zero0 = <Object>[0.0];
  const zero1 = <Object>[zero0, zero0];
  const zero2 = <Object>[zero1, zero1];
  const zero3 = <Object>[zero2, zero2];
  const zero4 = <Object>[zero3, zero3];
  const zero5 = <Object>[zero4, zero4];
  const zero6 = <Object>[zero5, zero5];
  const zero7 = <Object>[zero6, zero6];
  const zero8 = <Object>[zero7, zero7];
  const zero9 = <Object>[zero8, zero8];
  const zero10 = <Object>[zero9, zero9];
  const zero11 = <Object>[zero10, zero10];
  const negative0 = <Object>[-0.0];
  const negative1 = <Object>[negative0, negative0];
  const negative2 = <Object>[negative1, negative1];
  const negative3 = <Object>[negative2, negative2];
  const negative4 = <Object>[negative3, negative3];
  const negative5 = <Object>[negative4, negative4];
  const negative6 = <Object>[negative5, negative5];
  const negative7 = <Object>[negative6, negative6];
  const negative8 = <Object>[negative7, negative7];
  const negative9 = <Object>[negative8, negative8];
  const negative10 = <Object>[negative9, negative9];
  const negative11 = <Object>[negative10, negative10];
  const whole0 = <Object>[0];
  const whole1 = <Object>[whole0, whole0];
  const whole2 = <Object>[whole1, whole1];
  const whole3 = <Object>[whole2, whole2];
  const whole4 = <Object>[whole3, whole3];
  const whole5 = <Object>[whole4, whole4];
  const whole6 = <Object>[whole5, whole5];
  const whole7 = <Object>[whole6, whole6];
  const whole8 = <Object>[whole7, whole7];
  const whole9 = <Object>[whole8, whole8];
  const whole10 = <Object>[whole9, whole9];
  const whole11 = <Object>[whole10, whole10];
  const nan0 = <Object>[double.nan];
  const nan1 = <Object>[nan0, nan0];
  const nan2 = <Object>[nan1, nan1];
  const nan3 = <Object>[nan2, nan2];
  const nan4 = <Object>[nan3, nan3];
  const nan5 = <Object>[nan4, nan4];
  const nan6 = <Object>[nan5, nan5];
  const nan7 = <Object>[nan6, nan6];
  const nan8 = <Object>[nan7, nan7];
  const nan9 = <Object>[nan8, nan8];
  const nan10 = <Object>[nan9, nan9];
  const nan11 = <Object>[nan10, nan10];
  const typed0 = <num>[0];
  const typed1 = <Object>[typed0, typed0];
  const typed2 = <Object>[typed1, typed1];
  const typed3 = <Object>[typed2, typed2];
  const typed4 = <Object>[typed3, typed3];
  const typed5 = <Object>[typed4, typed4];
  const typed6 = <Object>[typed5, typed5];
  const typed7 = <Object>[typed6, typed6];
  const typed8 = <Object>[typed7, typed7];
  const typed9 = <Object>[typed8, typed8];
  const typed10 = <Object>[typed9, typed9];
  const typed11 = <Object>[typed10, typed10];
  const again0 = <Object>[0.0];
  const again1 = <Object>[again0, again0];
  const again2 = <Object>[again1, again1];
  const again3 = <Object>[again2, again2];
  const again4 = <Object>[again3, again3];
  const again5 = <Object>[again4, again4];
  const again6 = <Object>[again5, again5];
  const again7 = <Object>[again6, again6];
  const again8 = <Object>[again7, again7];
  const again9 = <Object>[again8, again8];
  const again10 = <Object>[again9, again9];
  const again11 = <Object>[again10, again10];
  const text0 = <Object>['0.0'];
  const text1 = <Object>[text0, text0];
  const text2 = <Object>[text1, text1];
  const text3 = <Object>[text2, text2];
  const text4 = <Object>[text3, text3];
  const text5 = <Object>[text4, text4];
  const text6 = <Object>[text5, text5];
  const text7 = <Object>[text6, text6];
  const text8 = <Object>[text7, text7];
  const text9 = <Object>[text8, text8];
  const text10 = <Object>[text9, text9];
  const text11 = <Object>[text10, text10];
  const all = <Object>[
    zero11,
    negative11,
    whole11,
    nan11,
    typed11,
    again11,
    text11
  ];
  print([
    for (final a in all) [for (final b in all) identical(a, b) ? 1 : 0].join(),
  ]);
}

/// Two constants that have one value, by two operations: none is the other.
void oneValue() {
  const a = -1;
  const b = a + 0;
  const c = b + 0;
  const d = -0.5;
  const e = d + 0;
  const f = e + 0;
  const g = 'a\n$a';
  const h = g + '';
  const i = h + '';
  const k = true && !false;
  const l = k || false;
  const m = l || false;
  const list = [a, b, c, d, e, f, g, h, i, k, l, m];
  print([
    list,
    const [c],
    const [f],
    const [m]
  ]);
  print([
    identical(const [a], const [c]),
    identical(const [d], const [f]),
    identical(const [g], const [i]),
    identical(const [k], const [m]),
    identical(const [topC], const [c]),
    topList,
  ]);
}

/// The other operations, and values that are not plain numbers.
void operations() {
  const same0 = true;
  const same1 = identical(same0, same0);
  const same2 = identical(same1, same1);
  const same3 = identical(same2, same2);
  const same4 = identical(same3, same3);
  const same5 = identical(same4, same4);
  const same6 = identical(same5, same5);
  const same7 = identical(same6, same6);
  const same8 = identical(same7, same7);
  const same9 = identical(same8, same8);
  const same10 = identical(same9, same9);
  const same11 = identical(same10, same10);
  const same12 = identical(same11, same11);
  const same13 = identical(same12, same12);
  const same14 = identical(same13, same13);
  const same15 = identical(same14, same14);
  const same16 = identical(same15, same15);
  const same17 = identical(same16, same16);
  const same18 = identical(same17, same17);
  const same19 = identical(same18, same18);
  const same20 = identical(same19, same19);
  const same21 = identical(same20, same20);
  const same22 = identical(same21, same21);
  const same23 = identical(same22, same22);
  const same24 = identical(same23, same23);
  const same25 = identical(same24, same24);
  const same26 = identical(same25, same25);
  const same27 = identical(same26, same26);
  const same28 = identical(same27, same27);
  const same29 = identical(same28, same28);
  const num number0 = same0 ? 1 : 2;
  const num number1 = number0 + number0 - number0;
  const num number2 = number1 + number1 - number1;
  const num number3 = number2 + number2 - number2;
  const num number4 = number3 + number3 - number3;
  const num number5 = number4 + number4 - number4;
  const num number6 = number5 + number5 - number5;
  const num number7 = number6 + number6 - number6;
  const num number8 = number7 + number7 - number7;
  const num number9 = number8 + number8 - number8;
  const num number10 = number9 + number9 - number9;
  const num number11 = number10 + number10 - number10;
  const num number12 = number11 + number11 - number11;
  const num number13 = number12 + number12 - number12;
  const num number14 = number13 + number13 - number13;
  const num number15 = number14 + number14 - number14;
  const num number16 = number15 + number15 - number15;
  const num number17 = number16 + number16 - number16;
  const num number18 = number17 + number17 - number17;
  const num number19 = number18 + number18 - number18;
  const num number20 = number19 + number19 - number19;
  const num number21 = number20 + number20 - number20;
  const num number22 = number21 + number21 - number21;
  const num number23 = number22 + number22 - number22;
  const num number24 = number23 + number23 - number23;
  const num number25 = number24 + number24 - number24;
  const num number26 = number25 + number25 - number25;
  const num number27 = number26 + number26 - number26;
  const num number28 = number27 + number27 - number27;
  const num number29 = number28 + number28 - number28;
  const String text0 = '\n';
  const String text1 = text0 == '' ? text0 : ('${text0}' as String);
  const String text2 = text1 == '' ? text1 : ('${text1}' as String);
  const String text3 = text2 == '' ? text2 : ('${text2}' as String);
  const String text4 = text3 == '' ? text3 : ('${text3}' as String);
  const String text5 = text4 == '' ? text4 : ('${text4}' as String);
  const String text6 = text5 == '' ? text5 : ('${text5}' as String);
  const String text7 = text6 == '' ? text6 : ('${text6}' as String);
  const String text8 = text7 == '' ? text7 : ('${text7}' as String);
  const String text9 = text8 == '' ? text8 : ('${text8}' as String);
  const String text10 = text9 == '' ? text9 : ('${text9}' as String);
  const String text11 = text10 == '' ? text10 : ('${text10}' as String);
  const String text12 = text11 == '' ? text11 : ('${text11}' as String);
  const String text13 = text12 == '' ? text12 : ('${text12}' as String);
  const String text14 = text13 == '' ? text13 : ('${text13}' as String);
  const String text15 = text14 == '' ? text14 : ('${text14}' as String);
  const String text16 = text15 == '' ? text15 : ('${text15}' as String);
  const String text17 = text16 == '' ? text16 : ('${text16}' as String);
  const String text18 = text17 == '' ? text17 : ('${text17}' as String);
  const String text19 = text18 == '' ? text18 : ('${text18}' as String);
  const String text20 = text19 == '' ? text19 : ('${text19}' as String);
  const String text21 = text20 == '' ? text20 : ('${text20}' as String);
  const String text22 = text21 == '' ? text21 : ('${text21}' as String);
  const String text23 = text22 == '' ? text22 : ('${text22}' as String);
  const String text24 = text23 == '' ? text23 : ('${text23}' as String);
  const String text25 = text24 == '' ? text24 : ('${text24}' as String);
  const String text26 = text25 == '' ? text25 : ('${text25}' as String);
  const String text27 = text26 == '' ? text26 : ('${text26}' as String);
  const String text28 = text27 == '' ? text27 : ('${text27}' as String);
  const String text29 = text28 == '' ? text28 : ('${text28}' as String);
  const P object0 = P(1, 2);
  const P object1 = same0 ? object0 : P(object0, object0);
  const P object2 = same0 ? object1 : P(object1, object1);
  const P object3 = same0 ? object2 : P(object2, object2);
  const P object4 = same0 ? object3 : P(object3, object3);
  const P object5 = same0 ? object4 : P(object4, object4);
  const P object6 = same0 ? object5 : P(object5, object5);
  const P object7 = same0 ? object6 : P(object6, object6);
  const P object8 = same0 ? object7 : P(object7, object7);
  const P object9 = same0 ? object8 : P(object8, object8);
  const P object10 = same0 ? object9 : P(object9, object9);
  const P object11 = same0 ? object10 : P(object10, object10);
  const P object12 = same0 ? object11 : P(object11, object11);
  const P object13 = same0 ? object12 : P(object12, object12);
  const P object14 = same0 ? object13 : P(object13, object13);
  const P object15 = same0 ? object14 : P(object14, object14);
  const P object16 = same0 ? object15 : P(object15, object15);
  const P object17 = same0 ? object16 : P(object16, object16);
  const P object18 = same0 ? object17 : P(object17, object17);
  const P object19 = same0 ? object18 : P(object18, object18);
  const P object20 = same0 ? object19 : P(object19, object19);
  const P object21 = same0 ? object20 : P(object20, object20);
  const P object22 = same0 ? object21 : P(object21, object21);
  const P object23 = same0 ? object22 : P(object22, object22);
  const P object24 = same0 ? object23 : P(object23, object23);
  const P object25 = same0 ? object24 : P(object24, object24);
  const P object26 = same0 ? object25 : P(object25, object25);
  const P object27 = same0 ? object26 : P(object26, object26);
  const P object28 = same0 ? object27 : P(object27, object27);
  const P object29 = same0 ? object28 : P(object28, object28);
  const flag0 = same0 is bool;
  const flag1 = (flag0 == flag0) is bool;
  const flag2 = (flag1 == flag1) is bool;
  const flag3 = (flag2 == flag2) is bool;
  const flag4 = (flag3 == flag3) is bool;
  const flag5 = (flag4 == flag4) is bool;
  const flag6 = (flag5 == flag5) is bool;
  const flag7 = (flag6 == flag6) is bool;
  const flag8 = (flag7 == flag7) is bool;
  const flag9 = (flag8 == flag8) is bool;
  const flag10 = (flag9 == flag9) is bool;
  const flag11 = (flag10 == flag10) is bool;
  const flag12 = (flag11 == flag11) is bool;
  const flag13 = (flag12 == flag12) is bool;
  const flag14 = (flag13 == flag13) is bool;
  const flag15 = (flag14 == flag14) is bool;
  const flag16 = (flag15 == flag15) is bool;
  const flag17 = (flag16 == flag16) is bool;
  const flag18 = (flag17 == flag17) is bool;
  const flag19 = (flag18 == flag18) is bool;
  const flag20 = (flag19 == flag19) is bool;
  const flag21 = (flag20 == flag20) is bool;
  const flag22 = (flag21 == flag21) is bool;
  const flag23 = (flag22 == flag22) is bool;
  const flag24 = (flag23 == flag23) is bool;
  const flag25 = (flag24 == flag24) is bool;
  const flag26 = (flag25 == flag25) is bool;
  const flag27 = (flag26 == flag26) is bool;
  const flag28 = (flag27 == flag27) is bool;
  const flag29 = (flag28 == flag28) is bool;
  print(const [same29, number29, text29, flag29]);
  print(identical(const [object29], const [P(1, 2)]));
}

/// Empty ones behind a condition whose type does not say `bool`.
void conditions() {
  const dynamic off = false;
  const few0 = <Object>[];
  const few1 = <Object>[if (off) 0, ...few0, if (!off) ...few0];
  const few2 = <Object>[if (off) 0, ...few1, ...few1];
  const few3 = <Object>[if (off) 0, ...few2, ...few2];
  const few4 = <Object>[if (off) 0, ...few3, ...few3];
  const few5 = <Object>[if (off) 0, ...few4, ...few4];
  const few6 = <Object>[if (off) 0, ...few5, ...few5];
  const few7 = <Object>[if (off) 0, ...few6, ...few6];
  const few8 = <Object>[if (off) 0, ...few7, ...few7];
  const few9 = <Object>[if (off) 0, ...few8, ...few8];
  const few10 = <Object>[if (off) 0, ...few9, ...few9];
  const few11 = <Object>[if (off) 0, ...few10, ...few10];
  const few12 = <Object>[if (off) 0, ...few11, ...few11];
  const few13 = <Object>[if (off) 0, ...few12, ...few12];
  const few14 = <Object>[if (off) 0, ...few13, ...few13];
  const few15 = <Object>[if (off) 0, ...few14, ...few14];
  const few16 = <Object>[if (off) 0, ...few15, ...few15];
  const few17 = <Object>[if (off) 0, ...few16, ...few16];
  const few18 = <Object>[if (off) 0, ...few17, ...few17];
  const few19 = <Object>[if (off) 0, ...few18, ...few18];
  const few20 = <Object>[if (off) 0, ...few19, ...few19];
  const few21 = <Object>[if (off) 0, ...few20, ...few20];
  const few22 = <Object>[if (off) 0, ...few21, ...few21];
  const few23 = <Object>[if (off) 0, ...few22, ...few22];
  const few24 = <Object>[if (off) 0, ...few23, ...few23];
  const few25 = <Object>[if (off) 0, ...few24, ...few24];
  const few26 = <Object>[if (off) 0, ...few25, ...few25];
  const few27 = <Object>[if (off) 0, ...few26, ...few26];
  const few28 = <Object>[if (off) 0, ...few27, ...few27];
  const few29 = <Object>[if (off) 0, ...few28, ...few28];
  print([
    identical(few29, const <Object>[]),
    identical(topFew29, const <Object>[]),
    identical(const <Object>[...topFew29, 1], const <Object>[1]),
  ]);
}

void main() {
  numbers();
  crossed();
  spreads();
  leaves();
  oneValue();
  operations();
  conditions();
}
