import 'shared.dart';

void run() {
  show('strong', () => [
        ofMain(),
        ofAlias(),
        ofVariable(),
        ofField(),
        ofChain(),
        ofType(),
        ofArgument(),
        ofPart(),
        ofKept(),
        PartStatics.method(),
        Statics.method(),
        Ext.method(),
      ]);
}
