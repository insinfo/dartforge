// **************************************************************************
// Generator: AngularDart Compiler
// **************************************************************************

import 'k06_alias_cru_com_limite_anulavel.dart';
import 'package:ngdart/src/core/linker/views/component_view.dart' as import0;
import 'k06_alias_cru_com_limite_anulavel.dart' as import1;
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

final List<Object> styles$K06AliasCruComLimiteAnulavel = const [];

class ViewK06AliasCruComLimiteAnulavel0 extends import0.ComponentView<import1.K06AliasCruComLimiteAnulavel> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  late final ViewContainer _appEl_2;
  late final import4.NgFor _NgFor_2_9;
  Object? _expr_0;
  static import5.ComponentStyles? _componentStyles;
  ViewK06AliasCruComLimiteAnulavel0(import6.View parentView, int parentIndex) : super(parentView, parentIndex, import7.ChangeDetectionCheckedState.checkAlways) {
    this.initComponentStyles();
    this.rootElement = import8.unsafeCast(import9.document.createElement('k06-alias-cru-com-limite-anulavel'));
  }
  static String? get _debugComponentUrl {
    return (import8.isDevMode ? 'asset:corpus_ngdart/lib/src/k06_alias_cru_com_limite_anulavel.dart' : null);
  }

  @override
  void build() {
    final parentRenderNode = this.initViewRoot();
    final doc = import9.document;
    final _el_0 = import10.appendElement<import9.HtmlElement>(doc, parentRenderNode, 'p');
    _el_0.append(this._textBinding_1.element);
    final _anchor_2 = import10.appendAnchor(parentRenderNode);
    this._appEl_2 = ViewContainer(2, null, this, _anchor_2);
    var _TemplateRef_2_8 = TemplateRef(this._appEl_2, viewFactory_K06AliasCruComLimiteAnulavel1);
    this._NgFor_2_9 = import4.NgFor(this._appEl_2, _TemplateRef_2_8);
    if (import12.isDevToolsEnabled) {
      import12.Inspector.instance.registerDirective(_anchor_2, this._NgFor_2_9);
    }
  }

  @override
  void detectChangesInternal() {
    final _ctx = this.ctx;
    final currVal_0 = _ctx.valor;
    if (import13.checkBinding(this._expr_0, currVal_0, 'valor', 'asset:corpus_ngdart/lib/src/k06_alias_cru_com_limite_anulavel.dart')) {
      if (import12.isDevToolsEnabled) {
        import12.Inspector.instance.recordInput(this._NgFor_2_9, 'ngForOf', currVal_0);
      }
      this._NgFor_2_9.ngForOf = currVal_0 /* REF:asset:corpus_ngdart/lib/src/k06_alias_cru_com_limite_anulavel.dart:279:302 */;
      this._expr_0 = currVal_0;
    }
    if ((!import13.debugThrowIfChanged)) {
      this._NgFor_2_9.ngDoCheck();
    }
    this._appEl_2.detectChangesInNestedViews();
    this._textBinding_1.updateText(import14.interpolate0(_ctx.valor)) /* REF:asset:corpus_ngdart/lib/src/k06_alias_cru_com_limite_anulavel.dart:263:272 */;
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
      _componentStyles = (styles = import5.ComponentStyles.unscoped(styles$K06AliasCruComLimiteAnulavel, _debugComponentUrl));
      if (import8.isDevMode) {
        import5.ComponentStyles.debugOnClear(_debugClearComponentStyles);
      }
    }
    this.componentStyles = styles;
  }
}

const _K06AliasCruComLimiteAnulavelNgFactory = ComponentFactory<import1.K06AliasCruComLimiteAnulavel>('k06-alias-cru-com-limite-anulavel', viewFactory_K06AliasCruComLimiteAnulavelHost0);
ComponentFactory<import1.K06AliasCruComLimiteAnulavel> get K06AliasCruComLimiteAnulavelNgFactory {
  return _K06AliasCruComLimiteAnulavelNgFactory;
}

ComponentFactory<import1.K06AliasCruComLimiteAnulavel> createK06AliasCruComLimiteAnulavelFactory() {
  return ComponentFactory('k06-alias-cru-com-limite-anulavel', viewFactory_K06AliasCruComLimiteAnulavelHost0);
}

class _ViewK06AliasCruComLimiteAnulavel1 extends import16.EmbeddedView<import1.K06AliasCruComLimiteAnulavel> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  _ViewK06AliasCruComLimiteAnulavel1(import17.RenderView parentView, int parentIndex) : super(parentView, parentIndex);
  @override
  void build() {
    final doc = import9.document;
    final _el_0 = import8.unsafeCast(doc.createElement('i'));
    _el_0.append(this._textBinding_1.element);
    this.initRootNode(_el_0);
  }

  @override
  void detectChangesInternal() {
    final local_x = import8.unsafeCast<num?>(this.locals['\$implicit']);
    this._textBinding_1.updateTextWithPrimitive(local_x) /* REF:asset:corpus_ngdart/lib/src/k06_alias_cru_com_limite_anulavel.dart:303:308 */;
  }
}

import16.EmbeddedView<void> viewFactory_K06AliasCruComLimiteAnulavel1(import17.RenderView parentView, int parentIndex) {
  return _ViewK06AliasCruComLimiteAnulavel1(parentView, parentIndex);
}

final List<Object> styles$K06AliasCruComLimiteAnulavelHost = const [];

class _ViewK06AliasCruComLimiteAnulavelHost0 extends import19.HostView<import1.K06AliasCruComLimiteAnulavel> {
  @override
  void build() {
    this.componentView = ViewK06AliasCruComLimiteAnulavel0(this, 0);
    final _el_0 = this.componentView.rootElement;
    this.component = import1.K06AliasCruComLimiteAnulavel();
    this.initRootNode(_el_0);
  }
}

import19.HostView<import1.K06AliasCruComLimiteAnulavel> viewFactory_K06AliasCruComLimiteAnulavelHost0() {
  return _ViewK06AliasCruComLimiteAnulavelHost0();
}
