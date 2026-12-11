//! Runs a Xilem view tree on our host instead of `xilem`'s winit runner.
//!
//! This replaces `xilem::driver::MasonryDriver` (winit-bound). Everything below `MasonryRoot`
//! (views, reconciliation, async tasks) is `xilem_masonry` unchanged.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, NewWidget, Widget, WidgetId};
use masonry::widgets::Passthrough;
use smithay_client_toolkit::reexports::calloop::channel::Sender;
use xilem_core::{
    DynMessage, MessageCtx, MessageResult, ProxyError, RawProxy, SendMessage, View, ViewId,
    ViewMarker, ViewPathTracker,
};
use xilem_masonry::core::Mut;
use xilem_masonry::{InitialRootWidget, MasonryRoot, Pod, ViewCtx, WidgetView};

/// Messages that wake the host's event loop from other threads.
pub enum HostMsg {
    /// A Xilem async task (task/worker views) produced a message.
    Async(Arc<[ViewId]>, SendMessage),
    /// Something outside the view tree changed (for example another process wrote to the
    /// database): give the app a chance to refresh and re-run its logic.
    External,
    /// An AT-SPI client asked for an action.
    Access(accesskit::ActionRequest),
    /// An AT-SPI client started listening: send it a full tree.
    AccessActivated,
}

/// Cloneable, thread-safe handle to wake the host.
#[derive(Clone)]
pub struct Waker(pub(crate) Arc<Mutex<Sender<HostMsg>>>);

impl Waker {
    pub fn send(&self, msg: HostMsg) -> Result<(), HostMsg> {
        self.0.lock().unwrap().send(msg).map_err(|e| e.0)
    }
    /// Ask the host to call the app's external-change hook and re-run its logic.
    pub fn external_change(&self) {
        let _ = self.send(HostMsg::External);
    }
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker")
    }
}

#[derive(Debug)]
struct Proxy(Waker);

impl RawProxy for Proxy {
    fn send_message(&self, path: Arc<[ViewId]>, message: SendMessage) -> Result<(), ProxyError> {
        match self.0.send(HostMsg::Async(path, message)) {
            Ok(()) => Ok(()),
            Err(HostMsg::Async(_, message)) => Err(ProxyError::DriverFinished(message)),
            Err(_) => unreachable!(),
        }
    }
    fn dyn_debug(&self) -> &dyn std::fmt::Debug {
        self
    }
}

/// What the host needs from an app. Implemented for Xilem by [`XilemApp`].
pub trait App {
    fn build(&mut self, waker: Waker) -> NewWidget<dyn Widget>;
    fn on_start(&mut self, rr: &mut RenderRoot);
    fn on_action(&mut self, rr: &mut RenderRoot, widget: WidgetId, action: ErasedAction);
    fn on_async(&mut self, rr: &mut RenderRoot, path: Arc<[ViewId]>, message: SendMessage);
    fn on_external(&mut self, rr: &mut RenderRoot);
}

type RootState<State> = <MasonryRoot<State> as View<State, (), ViewCtx>>::ViewState;

pub struct XilemApp<State: 'static, Logic> {
    state: State,
    logic: Logic,
    /// Called on [`HostMsg::External`]; returns whether the view must be rebuilt.
    on_external: fn(&mut State) -> bool,
    runtime: Arc<tokio::runtime::Runtime>,
    root: Option<MasonryRoot<State>>,
    ctx: Option<ViewCtx>,
    view_state: Option<RootState<State>>,
}

impl<State: 'static, Logic, V> XilemApp<State, Logic>
where
    Logic: FnMut(&mut State) -> V,
    V: WidgetView<State>,
{
    pub fn new(state: State, logic: Logic, on_external: fn(&mut State) -> bool) -> Self {
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        Self {
            state,
            logic,
            on_external,
            runtime,
            root: None,
            ctx: None,
            view_state: None,
        }
    }

    fn rerun_logic(&mut self, rr: &mut RenderRoot) {
        let next = MasonryRoot::new((self.logic)(&mut self.state));
        let prev = self.root.take().unwrap();
        next.rebuild(
            &prev,
            self.view_state.as_mut().unwrap(),
            self.ctx.as_mut().unwrap(),
            rr,
            &mut self.state,
        );
        self.root = Some(next);
    }

    fn dispatch(&mut self, rr: &mut RenderRoot, path: Vec<ViewId>, message: DynMessage) {
        let ctx = self.ctx.as_mut().unwrap();
        let mut mctx = MessageCtx::new(std::mem::take(ctx.environment()), path, message);
        let result = self.root.as_ref().unwrap().message(
            self.view_state.as_mut().unwrap(),
            &mut mctx,
            rr,
            &mut self.state,
        );
        let (env, _, _) = mctx.finish();
        *self.ctx.as_mut().unwrap().environment() = env;
        match result {
            // As in xilem's driver: an action means app state changed, so re-run the logic.
            MessageResult::Action(()) => self.rerun_logic(rr),
            MessageResult::RequestRebuild => {
                let root = self.root.take().unwrap();
                root.rebuild(
                    &root,
                    self.view_state.as_mut().unwrap(),
                    self.ctx.as_mut().unwrap(),
                    rr,
                    &mut self.state,
                );
                self.root = Some(root);
            }
            MessageResult::Nop | MessageResult::Stale => {}
        }
    }
}

impl<State: 'static, Logic, V> App for XilemApp<State, Logic>
where
    Logic: FnMut(&mut State) -> V,
    V: WidgetView<State>,
{
    fn build(&mut self, waker: Waker) -> NewWidget<dyn Widget> {
        let mut ctx = ViewCtx::new(Arc::new(Proxy(waker)), self.runtime.clone());
        let root = MasonryRoot::new((self.logic)(&mut self.state));
        let (InitialRootWidget(pod), view_state) = root.build(&mut ctx, &mut self.state);
        self.root = Some(root);
        self.ctx = Some(ctx);
        self.view_state = Some(view_state);
        pod.new_widget.erased()
    }

    fn on_start(&mut self, rr: &mut RenderRoot) {
        if let Some(root) = rr.get_subwindow_root(0).downcast::<Passthrough>() {
            let fallback = root.inner().inner_id();
            rr.set_focus_fallback(Some(fallback));
        }
    }

    fn on_action(&mut self, rr: &mut RenderRoot, widget: WidgetId, action: ErasedAction) {
        let Some(path) = self.ctx.as_ref().unwrap().get_id_path(widget).cloned() else {
            return;
        };
        self.dispatch(rr, path, DynMessage(action));
    }

    fn on_async(&mut self, rr: &mut RenderRoot, path: Arc<[ViewId]>, message: SendMessage) {
        self.dispatch(rr, Vec::from(&*path), message.into());
    }

    fn on_external(&mut self, rr: &mut RenderRoot) {
        if (self.on_external)(&mut self.state) {
            self.rerun_logic(rr);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Stable author ids for agents and tests.

/// author id -> widget id, for the widgets currently in the tree.
pub(crate) static AUTHOR_IDS: Mutex<BTreeMap<String, WidgetId>> = Mutex::new(BTreeMap::new());

pub fn author_ids() -> BTreeMap<String, WidgetId> {
    AUTHOR_IDS.lock().unwrap().clone()
}

/// Wraps a view and gives its widget a stable author id.
pub struct AgentId<V> {
    id: Arc<str>,
    child: V,
}

/// `agent_id("save-button", button(...))`
pub fn agent_id<V>(id: impl Into<Arc<str>>, child: V) -> AgentId<V> {
    AgentId { id: id.into(), child }
}

/// Extension so any view can be tagged with `.agent_id("...")`.
pub trait AgentIdExt: Sized {
    fn agent_id(self, id: impl Into<Arc<str>>) -> AgentId<Self> {
        agent_id(id, self)
    }
}
impl<V: ViewMarker> AgentIdExt for V {}

impl<V> ViewMarker for AgentId<V> {}
impl<State: 'static, Action: 'static, V> View<State, Action, ViewCtx> for AgentId<V>
where
    V: WidgetView<State, Action>,
{
    type Element = Pod<V::Widget>;
    type ViewState = V::ViewState;

    fn build(&self, ctx: &mut ViewCtx, app_state: &mut State) -> (Self::Element, Self::ViewState) {
        let (pod, state) = self.child.build(ctx, app_state);
        AUTHOR_IDS.lock().unwrap().insert(self.id.to_string(), pod.new_widget.id());
        (pod, state)
    }

    fn rebuild(
        &self,
        prev: &Self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) {
        self.child
            .rebuild(&prev.child, view_state, ctx, element.reborrow_mut(), app_state);
        if self.id != prev.id {
            // Lists in Xilem are positional, so this widget may now show a different row.
            // Only drop the old id if it still points at this widget: a neighbour may
            // already have claimed it.
            let me = element.ctx.widget_id();
            let mut ids = AUTHOR_IDS.lock().unwrap();
            if ids.get(&*prev.id) == Some(&me) {
                ids.remove(&*prev.id);
            }
            ids.insert(self.id.to_string(), me);
        }
    }

    fn teardown(
        &self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        element: Mut<'_, Self::Element>,
    ) {
        let me = element.ctx.widget_id();
        let mut ids = AUTHOR_IDS.lock().unwrap();
        if ids.get(&*self.id) == Some(&me) {
            ids.remove(&*self.id);
        }
        drop(ids);
        self.child.teardown(view_state, ctx, element);
    }

    fn message(
        &self,
        view_state: &mut Self::ViewState,
        message: &mut MessageCtx,
        element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) -> MessageResult<Action> {
        self.child.message(view_state, message, element, app_state)
    }
}
