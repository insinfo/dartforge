// Writes crates/runtime/src/regexp_tables.rs: the Unicode properties and the
// case classes of the regular expressions, as the Dart VM that runs this
// program answers them. usage, with the VM 3.6.2 and with the VM 3.14:
// dart regexp_tables.dart > regexp_tables.rs
// dart regexp_tables.dart _ES2025 > regexp_tables_es2025.rs
import 'dart:io';

const categories = '''
C Other|Cc Control cntrl|Cf Format|Cn Unassigned|Co Private_Use|Cs Surrogate|L Letter|LC Cased_Letter|Ll Lowercase_Letter|Lm Modifier_Letter
Lo Other_Letter|Lt Titlecase_Letter|Lu Uppercase_Letter|M Mark Combining_Mark|Mc Spacing_Mark|Me Enclosing_Mark|Mn Nonspacing_Mark|N Number
Nd Decimal_Number digit|Nl Letter_Number|No Other_Number|P Punctuation punct|Pc Connector_Punctuation|Pd Dash_Punctuation|Pe Close_Punctuation
Pf Final_Punctuation|Pi Initial_Punctuation|Po Other_Punctuation|Ps Open_Punctuation|S Symbol|Sc Currency_Symbol|Sk Modifier_Symbol
Sm Math_Symbol|So Other_Symbol|Z Separator|Zl Line_Separator|Zp Paragraph_Separator|Zs Space_Separator''';
const binaries = '''
ASCII|ASCII_Hex_Digit AHex|Alphabetic Alpha|Any|Assigned|Bidi_Control Bidi_C|Bidi_Mirrored Bidi_M|Case_Ignorable CI|Cased
Changes_When_Casefolded CWCF|Changes_When_Casemapped CWCM|Changes_When_Lowercased CWL|Changes_When_NFKC_Casefolded CWKCF
Changes_When_Titlecased CWT|Changes_When_Uppercased CWU|Dash|Default_Ignorable_Code_Point DI|Deprecated Dep|Diacritic Dia|Emoji
Emoji_Component EComp|Emoji_Modifier EMod|Emoji_Modifier_Base EBase|Emoji_Presentation EPres|Extended_Pictographic ExtPict|Extender Ext
Grapheme_Base Gr_Base|Grapheme_Extend Gr_Ext|Hex_Digit Hex|IDS_Binary_Operator IDSB|IDS_Trinary_Operator IDST|ID_Continue IDC|ID_Start IDS
Ideographic Ideo|Join_Control Join_C|Logical_Order_Exception LOE|Lowercase Lower|Math|Noncharacter_Code_Point NChar|Pattern_Syntax Pat_Syn
Pattern_White_Space Pat_WS|Quotation_Mark QMark|Radical|Regional_Indicator RI|Sentence_Terminal STerm|Soft_Dotted SD|Terminal_Punctuation Term
Unified_Ideograph UIdeo|Uppercase Upper|Variation_Selector VS|White_Space WSpace space|XID_Continue XIDC|XID_Start XIDS''';
const scripts = '''
Adlm Adlam|Aghb Caucasian_Albanian|Ahom|Arab Arabic|Armi Imperial_Aramaic|Armn Armenian|Avst Avestan|Bali Balinese
Bamu Bamum|Bass Bassa_Vah|Batk Batak|Beng Bengali|Bhks Bhaiksuki|Bopo Bopomofo|Brah Brahmi|Brai Braille
Bugi Buginese|Buhd Buhid|Cakm Chakma|Cans Canadian_Aboriginal|Cari Carian|Cham|Cher Cherokee|Chrs Chorasmian
Copt Coptic Qaac|Cprt Cypriot|Cyrl Cyrillic|Deva Devanagari|Diak Dives_Akuru|Dogr Dogra|Dsrt Deseret|Dupl Duployan
Egyp Egyptian_Hieroglyphs|Elba Elbasan|Elym Elymaic|Ethi Ethiopic|Geor Georgian|Glag Glagolitic|Gong Gunjala_Gondi|Gonm Masaram_Gondi
Goth Gothic|Gran Grantha|Grek Greek|Gujr Gujarati|Guru Gurmukhi|Hang Hangul|Hani Han|Hano Hanunoo
Hatr Hatran|Hebr Hebrew|Hira Hiragana|Hluw Anatolian_Hieroglyphs|Hmng Pahawh_Hmong|Hmnp Nyiakeng_Puachue_Hmong|Hung Old_Hungarian|Ital Old_Italic
Java Javanese|Kali Kayah_Li|Kana Katakana|Khar Kharoshthi|Khmr Khmer|Khoj Khojki|Kits Khitan_Small_Script|Knda Kannada
Kthi Kaithi|Lana Tai_Tham|Laoo Lao|Latn Latin|Lepc Lepcha|Limb Limbu|Lina Linear_A|Linb Linear_B
Lisu|Lyci Lycian|Lydi Lydian|Mahj Mahajani|Maka Makasar|Mand Mandaic|Mani Manichaean|Marc Marchen
Medf Medefaidrin|Mend Mende_Kikakui|Merc Meroitic_Cursive|Mero Meroitic_Hieroglyphs|Mlym Malayalam|Modi|Mong Mongolian|Mroo Mro
Mtei Meetei_Mayek|Mult Multani|Mymr Myanmar|Nand Nandinagari|Narb Old_North_Arabian|Nbat Nabataean|Newa|Nkoo Nko
Nshu Nushu|Ogam Ogham|Olck Ol_Chiki|Orkh Old_Turkic|Orya Oriya|Osge Osage|Osma Osmanya|Palm Palmyrene
Pauc Pau_Cin_Hau|Perm Old_Permic|Phag Phags_Pa|Phli Inscriptional_Pahlavi|Phlp Psalter_Pahlavi|Phnx Phoenician|Plrd Miao|Prti Inscriptional_Parthian
Rjng Rejang|Rohg Hanifi_Rohingya|Runr Runic|Samr Samaritan|Sarb Old_South_Arabian|Saur Saurashtra|Sgnw SignWriting|Shaw Shavian
Shrd Sharada|Sidd Siddham|Sind Khudawadi|Sinh Sinhala|Sogd Sogdian|Sogo Old_Sogdian|Sora Sora_Sompeng|Soyo Soyombo
Sund Sundanese|Sylo Syloti_Nagri|Syrc Syriac|Tagb Tagbanwa|Takr Takri|Tale Tai_Le|Talu New_Tai_Lue|Taml Tamil
Tang Tangut|Tavt Tai_Viet|Telu Telugu|Tfng Tifinagh|Tglg Tagalog|Thaa Thaana|Thai|Tibt Tibetan
Tirh Tirhuta|Ugar Ugaritic|Vaii Vai|Wara Warang_Citi|Wcho Wancho|Xpeo Old_Persian|Xsux Cuneiform|Yezi Yezidi
Yiii Yi|Zanb Zanabazar_Square|Zinh Inherited Qaai|Zyyy Common|Zzzz Unknown|Vith Vithkuqi|Toto|Cpmn Cypro_Minoan
Ougr Old_Uyghur|Tnsa Tangsa|Kawi|Nagm Nag_Mundari|Gara Garay|Gukh Gurung_Khema|Krai Kirat_Rai|Onao Ol_Onal
Sunu Sunuwar|Todr Todhri|Tutg Tulu_Tigalari|Berf Beria_Erfe|Sidt Sidetic|Tayo Tai_Yo|Tols Tolong_Siki''';

/// The end of the names of the tables.
String suffix = '';

List<List<String>> names(String s) => [for (final x in s.trim().split(RegExp(r'[\n|]'))) x.trim().split(' ')];

final List<int> _plain = [for (var c = 0; c < 0x110000; c++) if (c < 0xd800 || c > 0xdfff) c];
final String text = String.fromCharCodes(_plain);
int code(int index) => index < 0xd800 ? index : index < 0xf800 ? index + 0x800 : 0x10000 + (index - 0xf800) ~/ 2;

/// The ranges, end not included, as [from, to, from, to…].
List<int> ranges(String property) {
  final re = RegExp('\\p{$property}+', unicode: true), one = RegExp('^\\p{$property}\$', unicode: true);
  final pairs = <(int, int)>[for (final m in re.allMatches(text)) ...split(code(m.start), m.end == text.length ? 0x110000 : code(m.end))];
  for (var c = 0xd800; c < 0xe000; c++) if (one.hasMatch(String.fromCharCode(c))) pairs.add((c, c + 1));
  pairs.sort((a, b) => a.$1 - b.$1);
  final out = <int>[];
  for (final (a, b) in pairs) {
    if (out.isNotEmpty && out.last == a) out.last = b; else out..add(a)..add(b);
  }
  return out;
}

/// The text has no surrogates: a run over them is two.
List<(int, int)> split(int a, int b) => a < 0xd800 && b > 0xe000 ? [(a, 0xd800), (0xe000, b)] : b == 0xe000 && a < 0xd800 ? [(a, 0xd800)] : [(a, b)];

final bytes = <int>[];
int varint(List<int> values) {
  final at = bytes.length;
  for (var v in values) {
    while (v >= 128) {
      bytes.add(v & 127 | 128);
      v >>= 7;
    }
    bytes.add(v);
  }
  return at;
}

int encoded(List<int> r) => varint([r.length ~/ 2, for (var i = 0; i < r.length; i++) i == 0 ? r[0] : r[i] - r[i - 1]]);

bool accepted(String property) {
  try {
    RegExp('\\p{$property}', unicode: true);
    return true;
  } on FormatException {
    return false;
  }
}

List<String> refused(String property) {
  stderr.writeln('not a property of this VM: $property');
  return const [];
}

void table(String name, String doc, String all, String Function(String) property) {
  final known = <String, int>{};
  print('\n/// $doc\nstatic $name$suffix: &[(&str, u32)] = &[');
  final rows = <(String, int)>[];
  for (final all in names(all)) {
    final n = [for (final x in all) if (accepted(property(x))) x else ...refused(property(x))];
    if (n.isEmpty) continue;
    final r = ranges(property(n.first));
    final at = known[r.join(' ')] ??= encoded(r);
    for (final x in n) rows.add((x, at));
  }
  rows.sort((a, b) => a.$1.compareTo(b.$1));
  for (final (x, at) in rows) print('    ("$x", $at),');
  print('];');
}

/// The classes of characters equal without case.
int classes(bool unicode) {
  final cased = [for (final r in [ranges('CWCM'), ranges('CWCF')]) for (var i = 0; i < r.length; i += 2) for (var c = r[i]; c < r[i + 1]; c++) c].toSet().toList()..sort();
  final seen = <int>{}, out = <int>[];
  final input = unicode ? text : text.substring(0, 0xf800);
  for (final c in cased) {
    if (seen.contains(c) || !unicode && c > 0xffff) continue;
    final re = RegExp(unicode ? '\\u{${c.toRadixString(16)}}' : '\\u${c.toRadixString(16).padLeft(4, '0')}', unicode: unicode, caseSensitive: false);
    final all = [for (final m in re.allMatches(input)) code(m.start)];
    if (!all.contains(c)) throw 'class of $c: $all';
    seen.addAll(all);
    if (all.length > 1) out..add(all.length)..addAll([for (var i = 0; i < all.length; i++) i == 0 ? all[0] : all[i] - all[i - 1]]);
  }
  return varint([...out, 0]);
}

void main(List<String> arguments) {
  if (arguments.isNotEmpty) suffix = arguments.single;
  final version = Platform.version.split(' ').first;
  print('''
// Generated by crates/runtime/tools/regexp_tables.dart with the Dart VM $version. Do not edit.
//
// The Unicode properties of `\\p{…}` and the characters that are equal without
// case, as the regular expressions of the VM answer them. `REGEXP_DATA$suffix` has,
// in LEB128, at the offset of each property the number of ranges and then the
// distances between their ends (the last not included); and at
// `REGEXP_CASE_UTF16$suffix` and `REGEXP_CASE_UNICODE$suffix` classes of characters (their
// number, the first, the distances), up to a zero.''');
  table('REGEXP_CATEGORIES', 'General categories: `\\p{Lu}`, `\\p{General_Category=Lu}`.', categories, (x) => x);
  table('REGEXP_BINARY', 'Binary properties: `\\p{Alphabetic}`.', binaries, (x) => x);
  table('REGEXP_SCRIPTS', '`\\p{Script=…}`.', scripts, (x) => 'Script=$x');
  table('REGEXP_SCRIPT_EXTENSIONS', '`\\p{Script_Extensions=…}`.', scripts, (x) => 'Script_Extensions=$x');
  print('\nconst REGEXP_CASE_UTF16$suffix: usize = ${classes(false)};');
  print('const REGEXP_CASE_UNICODE$suffix: usize = ${classes(true)};');
  print('\nstatic REGEXP_DATA$suffix: &[u8; ${bytes.length}] = b"\\');
  final line = StringBuffer();
  for (final b in bytes) {
    if (line.length > 96) {
      print('$line\\');
      line.clear();
    }
    line.write(b == 0x22 || b == 0x5c ? '\\${String.fromCharCode(b)}' : b > 0x20 && b < 0x7f ? String.fromCharCode(b) : '\\x${b.toRadixString(16).padLeft(2, '0')}');
  }
  print('$line";');
}
