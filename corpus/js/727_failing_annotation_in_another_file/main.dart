// erro-de-compilacao
// The constructor of an annotation is evaluated as any constant one: this
// one, of another file, fails with the argument written here.
import 'marks.dart' as marks;

@marks.Positive(1)
int counter = 1;

@marks.Positive(0)
void main() => print(counter);
