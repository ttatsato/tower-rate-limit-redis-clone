use std::{
    collections::HashMap,
    fmt::Debug,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};
use tracing::{
    Event, Id, Level, Subscriber,
    field::{Field, Visit},
    span::{Attributes, Record},
    subscriber::{self, DefaultGuard},
};
use tracing_subscriber::{
    Layer, Registry, filter::filter_fn, layer::Context, prelude::*, registry::LookupSpan,
};

const FILTER_TARGETS: [&str; 2] = [
    "tower_rate_limit_redis",
    concat!(env!("CARGO_CRATE_NAME"), "::"),
];
const SPAN_NAME: &str = "rate limit check";

pub const EVENT_RATE_LIMITED: (&str, Level) = ("rate limit exceeded", Level::INFO);
pub const EVENT_CHECK_FAILED: (&str, Level) = ("failed to check rate limit status", Level::ERROR);
pub const EVENT_FAILING_OPEN: (&str, Level) = ("failing open", Level::INFO);
pub const EVENT_TIMED_OUT: (&str, Level) = ("timed out", Level::ERROR);
pub const EVENT_PARSING: (&str, Level) = ("im parsing!!", Level::TRACE);
pub const EVENT_NOT_IN_SPAN: &str = "NOT IN SPAN";

type Fields = Vec<HashMap<String, String>>;

#[derive(Clone)]
pub struct Tester {
    created_count: Arc<AtomicUsize>,
    closed_count: Arc<AtomicUsize>,
    span_fields: Arc<Mutex<HashMap<String, Fields>>>,
    event_fields: Arc<Mutex<HashMap<(String, Level), Fields>>>,
}

impl Tester {
    fn new() -> Self {
        Self {
            created_count: Arc::new(AtomicUsize::new(0)),
            closed_count: Arc::new(AtomicUsize::new(0)),
            span_fields: Arc::new(Mutex::new(HashMap::new())),
            event_fields: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn assert_n_spans(&self, n: u16) {
        let n = n.into();
        assert_eq!(self.created_count.load(Ordering::SeqCst), n);
        assert_eq!(self.closed_count.load(Ordering::SeqCst), n);
    }

    pub fn assert_n_events(&self, n: u16, (message, level): (&str, Level)) {
        let count = self
            .event_fields
            .lock()
            .unwrap()
            .get(&(message.to_string(), level))
            .map(|v| v.len())
            .unwrap_or(0);
        assert_eq!(count, n.into());
    }

    pub fn assert_events_have_field(&self, (message, level): (&str, Level), field_name: &str) {
        for field in self
            .event_fields
            .lock()
            .unwrap()
            .get(&(message.to_string(), level))
            .unwrap_or(&vec![])
            .iter()
        {
            assert!(
                field.contains_key(field_name),
                "Event '{}' is missing field '{field_name}'",
                message
            );
        }
    }

    pub fn assert_spans_have_field(&self, name: &str, value: &str) {
        let value = value.to_string();
        self.span_fields
            .lock()
            .unwrap()
            .get(SPAN_NAME)
            .unwrap_or(&vec![])
            .iter()
            .for_each(|fields| assert_eq!(fields.get(name), Some(&value)));
    }
}

impl<S> Layer<S> for Tester
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, _attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(id)
            && span.metadata().name() == SPAN_NAME
        {
            self.created_count.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn on_record(&self, id: &Id, values: &Record<'_>, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(id)
            && span.metadata().name() == SPAN_NAME
        {
            let mut visitor = FieldVisitor::new();
            values.record(&mut visitor);
            self.span_fields
                .lock()
                .unwrap()
                .entry(SPAN_NAME.to_string())
                .or_default()
                .push(visitor.fields);
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let mut visitor = FieldVisitor::new();
        event.record(&mut visitor);
        let message = visitor.fields.get("message").cloned().unwrap_or_default();

        if message != EVENT_NOT_IN_SPAN {
            let span = ctx
                .event_span(event)
                .unwrap_or_else(|| panic!("Event is not in a span: {event:?}"))
                .metadata();
            assert_eq!(span.name(), SPAN_NAME);

            if !span.fields().iter().any(|f: Field| f.name() == "key") {
                panic!("Event '{message}' is attached to a span that does not have a key field",);
            }
        }

        let level = *event.metadata().level();
        self.event_fields
            .lock()
            .unwrap()
            .entry((message, level))
            .or_default()
            .push(visitor.fields);
    }

    fn on_close(&self, id: Id, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(&id)
            && span.metadata().name() == SPAN_NAME
        {
            self.closed_count.fetch_add(1, Ordering::SeqCst);
        }
    }
}

struct FieldVisitor {
    fields: HashMap<String, String>,
}

impl FieldVisitor {
    fn new() -> Self {
        Self {
            fields: HashMap::new(),
        }
    }
}

impl Visit for FieldVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.fields
            .insert(field.name().to_string(), format!("{:?}", value));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.fields
            .insert(field.name().to_string(), value.to_string());
    }

    fn record_bytes(&mut self, field: &Field, value: &[u8]) {
        self.fields
            .insert(field.name().to_string(), format_bytes(value));
    }
}

// only used in record_bytes to distinguish from strings in tests
pub fn format_bytes(bytes: &[u8]) -> String {
    format!("BYTES: {bytes:?}")
}

pub fn set_subscriber() -> (Tester, DefaultGuard) {
    let layer = Tester::new();
    let filter = filter_fn(|m| FILTER_TARGETS.iter().any(|t| m.target().starts_with(t)));
    let subscriber = Registry::default().with(layer.clone().with_filter(filter));
    (layer, subscriber::set_default(subscriber))
}
