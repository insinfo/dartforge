import 'shapes.dart';

const tearOffs = <Object>[
  Box.new,
  Box.named,
  Box.made,
  Box<int>.new,
  Box<int>.named,
  Box<int>.made,
  Plain.new,
  Plain.named,
  Mixed.new,
  Mixed.named,
  MixedBox.new,
  MixedBox<int>.new,
  NumberBox.new,
  NumberBox<int>.new,
  Renamed.new,
  IntBox.new,
  top,
  top<int>,
  plain,
  Box.same,
  Box.same<int>,
];

const holders = [
  Holder(Box.new),
  Holder(Box<int>.new),
  Holder(Mixed.new),
  Holder(MixedBox.new),
  Holder(NumberBox.new),
  Holder(top<int>),
];
const list = [Mixed.new];
const set = {Mixed.new, Box.new};
const map = {Mixed.new: Box<int>.new};
const record = (Mixed.new, box: Box<int>.new);

/// The same tear-offs, evaluated outside a constant.
List<Object> read() => [
      Box.new,
      Box.named,
      Box.made,
      Box<int>.new,
      Box<int>.named,
      Box<int>.made,
      Plain.new,
      Plain.named,
      Mixed.new,
      Mixed.named,
      MixedBox.new,
      MixedBox<int>.new,
      NumberBox.new,
      NumberBox<int>.new,
      Renamed.new,
      IntBox.new,
      top,
      top<int>,
      plain,
      Box.same,
      Box.same<int>,
    ];
