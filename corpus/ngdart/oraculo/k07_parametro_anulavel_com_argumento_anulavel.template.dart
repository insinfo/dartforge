// **************************************************************************
// Generator: AngularDart Compiler
// **************************************************************************

import 'k07_parametro_anulavel_com_argumento_anulavel.dart';
import 'package:ngdart/src/core/linker/views/component_view.dart' as import0;
import 'k07_parametro_anulavel_com_argumento_anulavel.dart' as import1;
import 'package:ngdart/src/runtime/text_binding.dart' as import2;
import 'package:ngdart/src/core/linker/view_container.dart';
import 'package:ngdart/src/common/directives/ng_for.dart' as import4;
import 'package:ngdart/src/core/linker/style_encapsulation.dart' as import5;
import 'package:ngdart/src/core/linker/views/view.dart' as import6;
import 'package:ngdart/src/meta/change_detection_constants.dart' as import7;
import 'package:ngdart/src/utilities.dart' as import8;
import 'dart:html' as import9;
import 'package:ngdart/src/runtime/dom_helpers.dart' as import10;
import 'package:ngdart/src/core/linker/template_ref.dart';
import 'package:ngdart/src/devtools.dart' as import12;
import 'package:ngdart/src/runtime/check_binding.dart' as import13;
import 'package:ngdart/src/runtime/interpolate.dart' as import14;
import 'package:ngdart/angular.dart';
import 'package:ngdart/src/core/linker/views/embedded_view.dart' as import16;
import 'package:ngdart/src/core/linker/views/render_view.dart' as import17;
import 'dart:core';
import 'package:ngdart/src/core/linker/views/host_view.dart' as import19;

final List<Object> styles$K07ParametroAnulavelComArgumentoAnulavel = const [];

class ViewK07ParametroAnulavelComArgumentoAnulavel0 extends import0.ComponentView<import1.K07ParametroAnulavelComArgumentoAnulavel> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  late final ViewContainer _appEl_2;
  late final import4.NgFor _NgFor_2_9;
  Object? _expr_0;
  static import5.ComponentStyles? _componentStyles;
  ViewK07ParametroAnulavelComArgumentoAnulavel0(import6.View parentView, int parentIndex) : super(parentView, parentIndex, import7.ChangeDetectionCheckedState.checkAlways) {
    this.initComponentStyles();
    this.rootElement = import8.unsafeCast(import9.document.createElement('k07-parametro-anulavel-com-argumento-anulavel'));
  }
  static String? get _debugComponentUrl {
    return (import8.isDevMode ? 'asset:corpus_ngdart/lib/src/k07_parametro_anulavel_com_argumento_anulavel.dart' : null);
  }

  @override
  void build() {
    final parentRenderNode = this.initViewRoot();
    final doc = import9.document;
    final _el_0 = import10.appendElement<import9.HtmlElement>(doc, parentRenderNode, 'p');
    _el_0.append(this._textBinding_1.element);
    final _anchor_2 = import10.appendAnchor(parentRenderNode);
    this._appEl_2 = ViewContainer(2, null, this, _anchor_2);
    var _TemplateRef_2_8 = TemplateRef(this._appEl_2, viewFactory_K07ParametroAnulavelComArgumentoAnulavel1);
    this._NgFor_2_9 = import4.NgFor(this._appEl_2, _TemplateRef_2_8);
    if (import12.isDevToolsEnabled) {
      import12.Inspector.instance.registerDirective(_anchor_2, this._NgFor_2_9);
    }
  }

  @override
  void detectChangesInternal() {
    final _ctx = this.ctx;
    final currVal_0 = _ctx.valor;
    if (import13.checkBinding(this._expr_0, currVal_0, 'valor', 'asset:corpus_ngdart/lib/src/k07_parametro_anulavel_com_argumento_anulavel.dart')) {
      if (import12.isDevToolsEnabled) {
        import12.Inspector.instance.recordInput(this._NgFor_2_9, 'ngForOf', currVal_0);
      }
      this._NgFor_2_9.ngForOf = currVal_0 /* REF:asset:corpus_ngdart/lib/src/k07_parametro_anulavel_com_argumento_anulavel.dart:282:305 */;
      this._expr_0 = currVal_0;
    }
    if ((!import13.debugThrowIfChanged)) {
      this._NgFor_2_9.ngDoCheck();
    }
    this._appEl_2.detectChangesInNestedViews();
    this._textBinding_1.updateText(import14.interpolate0(_ctx.valor)) /* REF:asset:corpus_ngdart/lib/src/k07_parametro_anulavel_com_argumento_anulavel.dart:266:275 */;
  }

  @override
  void destroyInternal() {
    this._appEl_2.destroyNestedViews();
  }

  static void _debugClearComponentStyles() {
    _componentStyles = null;
  }

  void initComponentStyles() {
    var styles = _componentStyles;
    if ((styles == null)) {
      _componentStyles = (styles = import5.ComponentStyles.unscoped(styles$K07ParametroAnulavelComArgumentoAnulavel, _debugComponentUrl));
      if (import8.isDevMode) {
        import5.ComponentStyles.debugOnClear(_debugClearComponentStyles);
      }
    }
    this.componentStyles = styles;
  }
}

const _K07ParametroAnulavelComArgumentoAnulavelNgFactory = ComponentFactory<import1.K07ParametroAnulavelComArgumentoAnulavel>('k07-parametro-anulavel-com-argumento-anulavel', viewFactory_K07ParametroAnulavelComArgumentoAnulavelHost0);
ComponentFactory<import1.K07ParametroAnulavelComArgumentoAnulavel> get K07ParametroAnulavelComArgumentoAnulavelNgFactory {
  return _K07ParametroAnulavelComArgumentoAnulavelNgFactory;
}

ComponentFactory<import1.K07ParametroAnulavelComArgumentoAnulavel> createK07ParametroAnulavelComArgumentoAnulavelFactory() {
  return ComponentFactory('k07-parametro-anulavel-com-argumento-anulavel', viewFactory_K07ParametroAnulavelComArgumentoAnulavelHost0);
}

class _ViewK07ParametroAnulavelComArgumentoAnulavel1 extends import16.EmbeddedView<import1.K07ParametroAnulavelComArgumentoAnulavel> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  _ViewK07ParametroAnulavelComArgumentoAnulavel1(import17.RenderView parentView, int parentIndex) : super(parentView, parentIndex);
  @override
  void build() {
    final doc = import9.document;
    final _el_0 = import8.unsafeCast(doc.createElement('i'));
    _el_0.append(this._textBinding_1.element);
    this.initRootNode(_el_0);
  }

  @override
  void detectChangesInternal() {
    final local_x = import8.unsafeCast<int?>(this.locals['\$implicit']);
    this._textBinding_1.updateTextWithPrimitive(local_x) /* REF:asset:corpus_ngdart/lib/src/k07_parametro_anulavel_com_argumento_anulavel.dart:306:311 */;
  }
}

import16.EmbeddedView<void> viewFactory_K07ParametroAnulavelComArgumentoAnulavel1(import17.RenderView parentView, int parentIndex) {
  return _ViewK07ParametroAnulavelComArgumentoAnulavel1(parentView, parentIndex);
}

final List<Object> styles$K07ParametroAnulavelComArgumentoAnulavelHost = const [];

class _ViewK07ParametroAnulavelComArgumentoAnulavelHost0 extends import19.HostView<import1.K07ParametroAnulavelComArgumentoAnulavel> {
  @override
  void build() {
    this.componentView = ViewK07ParametroAnulavelComArgumentoAnulavel0(this, 0);
    final _el_0 = this.componentView.rootElement;
    this.component = import1.K07ParametroAnulavelComArgumentoAnulavel();
    this.initRootNode(_el_0);
  }
}

import19.HostView<import1.K07ParametroAnulavelComArgumentoAnulavel> viewFactory_K07ParametroAnulavelComArgumentoAnulavelHost0() {
  return _ViewK07ParametroAnulavelComArgumentoAnulavelHost0();
}
