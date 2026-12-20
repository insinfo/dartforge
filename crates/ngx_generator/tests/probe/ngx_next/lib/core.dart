// The names that the probes resolve: the generators only read declarations, so
// nothing here has a body that works.

class Component {
  const Component([Object? a, Object? b]);
}

class Directive {
  const Directive([Object? a, Object? b]);
}

class HostDirective {
  const HostDirective([Object? a, Object? b]);
}

class Pipe {
  const Pipe([Object? a, Object? b]);
}

class Injectable {
  const Injectable([Object? a, Object? b]);
}

class Service {
  const Service({bool? autoProvided, Function? factory});
}

class Input {
  const Input([Object? a, Object? b]);
}

class Output {
  const Output([Object? a, Object? b]);
}

class HostBinding {
  const HostBinding([Object? a, Object? b]);
}

class HostListener {
  const HostListener([Object? a, Object? b]);
}

class ViewChild {
  const ViewChild([Object? a, Object? b]);
}

class ViewChildren {
  const ViewChildren([Object? a, Object? b]);
}

class ContentChild {
  const ContentChild([Object? a, Object? b]);
}

class ContentChildren {
  const ContentChildren([Object? a, Object? b]);
}

class Inject {
  const Inject([Object? a, Object? b]);
}

class Optional {
  const Optional([Object? a, Object? b]);
}

class Self {
  const Self([Object? a, Object? b]);
}

class SkipSelf {
  const SkipSelf([Object? a, Object? b]);
}

class Host {
  const Host([Object? a, Object? b]);
}

class Attribute {
  const Attribute([Object? a, Object? b]);
}

class InjectionToken {
  const InjectionToken([Object? a, Object? b]);
}

class Provider {
  const Provider([Object? a, Object? b]);
}

class TemplateRef<C> {}

class ElementRef<T> {}

class QueryList<T> {}

class EventEmitter<T> {}

class SimpleChanges {}

class ViewContainerRef {}

abstract class OnChanges {
  void ngOnChanges(SimpleChanges changes);
}

abstract class OnInit {
  void ngOnInit();
}

abstract class DoCheck {
  void ngDoCheck();
}

abstract class OnDestroy {
  void ngOnDestroy();
}

abstract class AfterViewInit {
  void ngAfterViewInit();
}

abstract class AfterContentInit {
  void ngAfterContentInit();
}

abstract class PipeTransform {}

enum ViewEncapsulation { emulated, none, shadowDom }

enum ChangeDetectionStrategy { onPush, eager }

abstract class Signal<T> {}

abstract class WritableSignal<T> {}

abstract class ModelSignal<T> {}

abstract class InputSignal<T> {}

abstract class OutputEmitterRef<T> {}

WritableSignal<T> signal<T>(T value) => throw UnimplementedError();

OutputEmitterRef<T> output<T>({String? alias}) => throw UnimplementedError();

bool booleanAttribute(Object? value) => value != null;

const input = Object();

const model = Object();

const viewChild = Object();

const viewChildren = Object();

const contentChild = Object();

const contentChildren = Object();

const customElementsSchema = Object();

const noErrorsSchema = Object();

class Version {}
