// `..` stops at the root of the package: these are package:pk/state.dart.
import '../../../../state.dart' as above;
import '../../state.dart' as root;
import '../state.dart' as near;

bool get sameLibrary => root.Tint.red == near.Tint.red && above.C == near.C;
