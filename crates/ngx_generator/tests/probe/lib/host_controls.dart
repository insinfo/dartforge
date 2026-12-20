import 'package:ngx_next/core.dart';

import 'transforms.dart';

@Directive(selector: '[formField]')
class FieldDirective {
  static const ngControlPassThroughInput = 'formField';
  final formField = input.required<Object?>();
  void ngControlCreate(Object host) {}
  void ngControlUpdate(Object host) {}
}

@Directive()
class StateDirective {
  final state = model<String>('');
}

@Component(
  selector: 'state-control',
  template: '',
  hostDirectives: [
    HostDirective(StateDirective, inputs: ['state: value'], outputs: ['stateChange: valueChange'])
  ],
)
class StateControl {}

@Directive()
class BaseControl implements OnChanges {
  final value = model<String>('');
  final disabled = input<bool>(false);
  @Input(null, false, booleanAttribute)
  bool touched = false;
  @Output()
  final blurred = EventEmitter<int>();

  @override
  void ngOnChanges(SimpleChanges changes) {}
}

@Directive(hostDirectives: [
  HostDirective(BaseControl, inputs: ['disabled', 'value', 'touched'], outputs: ['valueChange', 'blurred'])
])
class Intermediary {}

@Component(selector: 'transitive-control', template: '', hostDirectives: [Intermediary])
class TransitiveControl {}

/// Has a model and exposes another one with the same name.
@Component(
  selector: 'both-control',
  template: '',
  hostDirectives: [
    HostDirective(BaseControl, inputs: ['value', 'touched'], outputs: ['valueChange'])
  ],
)
class BothControl {
  final value = model<String>('');
  @Input()
  bool touched = false;
}

@Component(
  selector: 'check-control',
  template: '',
  hostDirectives: [
    HostDirective(StateDirective, inputs: ['state: checked'], outputs: ['stateChange: checkedChange'])
  ],
)
class CheckControl {}

@Component(
  selector: 'composed-control',
  template: '{{ value() }}',
  hostDirectives: [
    HostDirective(FieldDirective, inputs: ['formField'])
  ],
)
class ComposedControl {
  final value = model<String>('');
}

@Directive(selector: '[written]')
class Written {
  @Input(null, false, Parsers.parse)
  set value(int v) {}
  @Output()
  final valueChange = EventEmitter<int>();
}

@Directive(selector: '[applies-state]', hostDirectives: [
  HostDirective(StateDirective, inputs: ['state: value'], outputs: ['stateChange: valueChange'])
])
class AppliesState {}

@Component(
  selector: 'host-controls',
  imports: [
    FieldDirective, StateControl, TransitiveControl, BothControl, CheckControl, ComposedControl, Written, AppliesState, //
    Upper,
  ],
  template: r'''
    <state-control [formField]="f"></state-control>
    <transitive-control [formField]="f"></transitive-control>
    <both-control [formField]="f"></both-control>
    <check-control [formField]="f"></check-control>
    <composed-control [formField]="f"></composed-control>
    <input [formField]="f" written>
    <input [formField]="f" applies-state>
    <input [formField]="f" upper="a">
    <transitive-control [formField]="f" upper></transitive-control>
  ''',
)
class HostControls {
  Object? f;
}
