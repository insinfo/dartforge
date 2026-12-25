augment library 'package:annotated_loop/total.dart';

import 'dart:core' as prefix0;
import 'package:annotated_loop/total.dart' as prefix1;

prefix0.int totalTwice(prefix0.int n) => prefix1.total(n) + prefix1.total(n);
prefix0.List<prefix0.int> evensTwice(prefix0.List<prefix0.int> values) => prefix1.evens(values) + prefix1.evens(values);
