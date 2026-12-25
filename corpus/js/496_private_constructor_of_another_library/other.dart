class Parent {
  Parent();
  Parent._hidden();
}

mixin M {}

class Mixed = Parent with M;

Object use() => [Parent._hidden, Mixed._hidden];
