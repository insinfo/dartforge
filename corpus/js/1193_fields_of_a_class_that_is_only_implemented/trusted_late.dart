// a trusted `late` field of a class that another one only implements
final log = <String>[];

class Late {
  @pragma('dart2js:late:trust')
  late int ready;
}

abstract class ReadsLate implements Late {
  int twice() => ready + this.ready;
  int get first => ready;
}

class Mine extends ReadsLate {
  @override
  int get ready {
    log.add('ready');
    return 21;
  }

  @override
  set ready(int v) => log.add('set $v');
}

void run() {
  print('${Mine().twice()} $log');
  log.clear();
  print('${Mine().first} ${(Late()..ready = 2).ready} $log');
}
