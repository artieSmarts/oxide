//! Async Traits with GATs Infrastructure (2025)
//!
//! This module provides the foundational infrastructure for async traits with Generic Associated Types (GATs)
//! throughout the Oxide codebase. Enables zero-cost abstractions for async operations with compile-time
//! type safety and performance optimizations.

#![cfg_attr(feature = "nightly", feature(generic_associated_types))]
#![cfg_attr(feature = "nightly", feature(async_fn_in_trait))]
#![cfg_attr(feature = "nightly", feature(return_position_impl_trait_in_trait))]
#![cfg_attr(feature = "nightly", feature(impl_trait_in_assoc_type))]

use crate::custom_futures::{Stream, StreamExt, stream};
use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;

/// Core GAT-enabled trait for async operations with associated types

pub trait AsyncGat<T: ?Sized> {
    type Output<'a>: 'a
    where
        Self: 'a,
        T: 'a;
    type Error: std::error::Error;

    async fn execute<'a>(&'a self, input: &'a T) -> Result<Self::Output<'a>, Self::Error>;
}

/// Streaming GAT trait for handling async iterators with associated lifetimes

pub trait AsyncStreamGat<T: ?Sized> {
    type Item<'a>: 'a
    where
        Self: 'a,
        T: 'a;
    type Stream<'a>: stream::Stream<Item = Self::Item<'a>>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;
    async fn stream<'a>(&'a self, input: &'a T) -> Self::Stream<'a>;
}

/// Builder pattern GAT for constructing async operations

pub trait AsyncBuilderGat<T: ?Sized> {
    type Builder<'a>
    where
        Self: 'a,
        T: 'a;
    type Output;

    type Error: std::error::Error;

    async fn build<'a>(&'a self, input: &'a T) -> Self::Builder<'a>;
    async fn execute(builder: Self::Builder<'_>) -> Result<Self::Output, Self::Error>;
}

/// Resource management GAT for async resource handling

pub trait AsyncResourceGat<T: ?Sized> {
    type Resource<'a>
    where
        Self: 'a,
        T: 'a;
    type Guard<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn acquire<'a>(&'a self, input: &'a T) -> Result<Self::Guard<'a>, Self::Error>;
    async fn release(guard: Self::Guard<'_>) -> Result<(), Self::Error>;
}

/// Pipeline GAT for async data processing chains

pub trait AsyncPipelineGat<T: ?Sized, U: ?Sized> {
    type Processor<'a, 'b>
    where
        Self: 'a,
        T: 'a,
        U: 'b;
    type Result<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;
    async fn process<'a>(
        &'a self,
        input: &'a T,
        processor: Self::Processor<'a, '_>,
    ) -> Self::Result<'a>;
}

/// Context-aware GAT for async operations with execution contexts

pub trait AsyncContextGat<T: ?Sized, C: ?Sized> {
    type Context<'a>
    where
        Self: 'a,
        C: 'a;
    type Result<'a>
    where
        Self: 'a,
        T: 'a,
        C: 'a;

    type Error: std::error::Error;
    async fn execute_with_context<'a>(&'a self, input: &'a T, context: &'a C) -> Self::Result<'a>;
}

/// Factory GAT for creating async instances with associated lifetimes

pub trait AsyncFactoryGat<T: ?Sized> {
    type Instance<'a>
    where
        Self: 'a,
        T: 'a;
    type Config;

    type Error: std::error::Error;

    async fn create<'a>(
        &'a self,
        config: &'a Self::Config,
        input: &'a T,
    ) -> Result<Self::Instance<'a>, Self::Error>;
}

/// Transformer GAT for async type transformations

pub trait AsyncTransformerGat<T: ?Sized, U: ?Sized> {
    type Transformer<'a, 'b>
    where
        Self: 'a,
        T: 'a,
        U: 'b;

    type Error: std::error::Error;

    async fn transform<'a, 'b>(
        &'a self,
        input: &'a T,
        transformer: Self::Transformer<'a, 'b>,
    ) -> Result<&'b U, Self::Error>;
}

/// Cache GAT for async caching with lifetime-managed entries

pub trait AsyncCacheGat<K: ?Sized + 'static, V: ?Sized + 'static> {
    type Entry<'a>: 'a
    where
        Self: 'a,
        K: 'a,
        V: 'a;
    type KeyRef<'a>: 'a
    where
        Self: 'a,
        K: 'a;

    type Error: std::error::Error;

    async fn get<'a>(&'a self, key: Self::KeyRef<'a>) -> Option<Self::Entry<'a>>;
    async fn insert<'a>(&'a self, key: Self::KeyRef<'a>, value: &'a V) -> Result<(), Self::Error>;
}

/// Iterator GAT for async iteration patterns

pub trait AsyncIteratorGat<T: ?Sized> {
    type Next<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;
    async fn next<'a>(&'a mut self, input: &'a T) -> Option<Self::Next<'a>>;
}

/// Validator GAT for async validation with detailed error contexts

pub trait AsyncValidatorGat<T: ?Sized> {
    type ValidationResult<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;
    async fn validate<'a>(&'a self, input: &'a T) -> Self::ValidationResult<'a>;
}

/// Messenger GAT for async communication patterns

pub trait AsyncMessengerGat<T: ?Sized, M: ?Sized> {
    type Message<'a>
    where
        Self: 'a,
        M: 'a,
        T: 'a;
    type Response<'a>
    where
        Self: 'a,
        T: 'a,
        M: 'a;

    type Error: std::error::Error;

    async fn send<'a>(
        &'a self,
        target: &'a T,
        message: Self::Message<'a>,
    ) -> Result<Self::Response<'a>, Self::Error>;
}

/// Scheduler GAT for async task scheduling with lifetime management

pub trait AsyncSchedulerGat<T: ?Sized> {
    type Task<'a>
    where
        Self: 'a,
        T: 'a;
    type Schedule<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn schedule<'a>(
        &'a self,
        task: Self::Task<'a>,
    ) -> Result<Self::Schedule<'a>, Self::Error>;
    async fn execute(schedule: Self::Schedule<'_>) -> Result<(), Self::Error>;
}

/// Serializer GAT for async serialization with zero-copy operations

pub trait AsyncSerializerGat<T: ?Sized> {
    type Serialized<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn serialize<'a>(&'a self, input: &'a T) -> Result<Self::Serialized<'a>, Self::Error>;
}

/// Deserializer GAT for async deserialization with lifetime safety

pub trait AsyncDeserializerGat<T: ?Sized + 'static> {
    type Deserialized<'a>
    where
        Self: 'a;

    type Error: std::error::Error;

    async fn deserialize<'a>(
        &'a self,
        input: &'a [u8],
    ) -> Result<Self::Deserialized<'a>, Self::Error>;
}

/// Handler GAT for async event handling with associated types

pub trait AsyncHandlerGat<E: ?Sized> {
    type Event<'a>
    where
        Self: 'a,
        E: 'a;
    type Result<'a>
    where
        Self: 'a,
        E: 'a;

    type Error: std::error::Error;
    async fn handle<'a>(&'a self, event: Self::Event<'a>) -> Self::Result<'a>;
}

/// Observer GAT for async observation patterns

pub trait AsyncObserverGat<T: ?Sized> {
    type Observation<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;
    async fn observe<'a>(&'a self, target: &'a T) -> Self::Observation<'a>;
}

/// Coordinator GAT for async coordination of multiple operations

pub trait AsyncCoordinatorGat<T: ?Sized> {
    type Coordination<'a>
    where
        Self: 'a,
        T: 'a;
    type Participant<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn coordinate<'a>(
        &'a self,
        participants: &'a [Self::Participant<'a>],
    ) -> Result<Self::Coordination<'a>, Self::Error>;
}

/// Adapter GAT for async adapter patterns with type conversion

pub trait AsyncAdapterGat<T: ?Sized + 'static, U: ?Sized + 'static> {
    type Adapted<'a>
    where
        Self: 'a,
        T: 'a,
        U: 'a;

    type Error: std::error::Error;

    async fn adapt<'a>(&'a self, input: &'a T) -> Result<Self::Adapted<'a>, Self::Error>;
}

/// Registry GAT for async service registration and discovery

pub trait AsyncRegistryGat<T: ?Sized> {
    type Service<'a>
    where
        Self: 'a,
        T: 'a;
    type Registration<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn register<'a>(
        &'a self,
        service: Self::Service<'a>,
    ) -> Result<Self::Registration<'a>, Self::Error>;
    async fn lookup<'a>(&'a self, criteria: &'a T) -> Option<Self::Service<'a>>;
}

/// Bridge GAT for async bridging between different contexts

pub trait AsyncBridgeGat<T: ?Sized, U: ?Sized> {
    type Bridge<'a, 'b>
    where
        Self: 'a,
        T: 'a,
        U: 'b;

    type Error: std::error::Error;

    async fn bridge<'a, 'b>(
        &'a self,
        from: &'a T,
        to: &'b U,
    ) -> Result<Self::Bridge<'a, 'b>, Self::Error>;
}

/// Composer GAT for async composition of operations

pub trait AsyncComposerGat<T: ?Sized> {
    type Composition<'a>
    where
        Self: 'a,
        T: 'a;
    type Component<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn compose<'a>(
        &'a self,
        components: &'a [Self::Component<'a>],
    ) -> Result<Self::Composition<'a>, Self::Error>;
}

/// Multiplexer GAT for async multiplexing of operations

pub trait AsyncMultiplexerGat<T: ?Sized> {
    type Multiplex<'a>
    where
        Self: 'a,
        T: 'a;
    type Channel<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn multiplex<'a>(
        &'a self,
        channels: &'a [Self::Channel<'a>],
    ) -> Result<Self::Multiplex<'a>, Self::Error>;
}

/// Demultiplexer GAT for async demultiplexing of operations

pub trait AsyncDemultiplexerGat<T: ?Sized> {
    type Demultiplex<'a>
    where
        Self: 'a,
        T: 'a;
    type Stream<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn demultiplex<'a>(&'a self, input: &'a T) -> Result<Self::Stream<'a>, Self::Error>;
}

/// Router GAT for async routing with lifetime-managed routes

pub trait AsyncRouterGat<T: ?Sized, R: ?Sized> {
    type Route<'a>
    where
        Self: 'a,
        R: 'a;
    type Destination<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn route<'a>(&'a self, input: &'a T) -> Result<Self::Destination<'a>, Self::Error>;
}

/// Distributor GAT for async distribution of work

pub trait AsyncDistributorGat<T: ?Sized> {
    type Distribution<'a>
    where
        Self: 'a,
        T: 'a;
    type Worker<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn distribute<'a>(
        &'a self,
        work: &'a T,
        workers: &'a [Self::Worker<'a>],
    ) -> Result<Self::Distribution<'a>, Self::Error>;
}

/// Collector GAT for async collection of results

pub trait AsyncCollectorGat<T: ?Sized> {
    type Collection<'a>
    where
        Self: 'a,
        T: 'a;
    type Item<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn collect<'a>(
        &'a self,
        items: &'a [Self::Item<'a>],
    ) -> Result<Self::Collection<'a>, Self::Error>;
}

/// Balancer GAT for async load balancing

pub trait AsyncBalancerGat<T: ?Sized> {
    type Balance<'a>
    where
        Self: 'a,
        T: 'a;
    type Load<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn balance<'a>(
        &'a self,
        loads: &'a [Self::Load<'a>],
    ) -> Result<Self::Balance<'a>, Self::Error>;
}

/// Monitor GAT for async monitoring and metrics collection

pub trait AsyncMonitorGat<T: ?Sized> {
    type Metrics<'a>
    where
        Self: 'a,
        T: 'a;
    type Probe<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn monitor<'a>(
        &'a self,
        target: &'a T,
        probe: Self::Probe<'a>,
    ) -> Result<Self::Metrics<'a>, Self::Error>;
}

/// Controller GAT for async control systems

pub trait AsyncControllerGat<T: ?Sized> {
    type Control<'a>
    where
        Self: 'a,
        T: 'a;
    type Feedback<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn control<'a>(
        &'a self,
        input: &'a T,
        feedback: Self::Feedback<'a>,
    ) -> Result<Self::Control<'a>, Self::Error>;
}

/// Gateway GAT for async gateway operations

pub trait AsyncGatewayGat<T: ?Sized> {
    type Gateway<'a>
    where
        Self: 'a,
        T: 'a;
    type Endpoint<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn gateway<'a>(&'a self, request: &'a T) -> Result<Self::Endpoint<'a>, Self::Error>;
}

/// Policy GAT for async policy enforcement

pub trait AsyncPolicyGat<T: ?Sized> {
    type Policy<'a>
    where
        Self: 'a,
        T: 'a;
    type Enforcement<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn enforce<'a>(&'a self, input: &'a T) -> Result<Self::Enforcement<'a>, Self::Error>;
}

/// Auditor GAT for async auditing and compliance

pub trait AsyncAuditorGat<T: ?Sized> {
    type Audit<'a>
    where
        Self: 'a,
        T: 'a;
    type Record<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn audit<'a>(&'a self, operation: &'a T) -> Result<Self::Record<'a>, Self::Error>;
}

/// Mediator GAT for async mediation patterns

pub trait AsyncMediatorGat<T: ?Sized> {
    type Mediation<'a>
    where
        Self: 'a,
        T: 'a;
    type Participant<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn mediate<'a>(
        &'a self,
        participants: &'a [Self::Participant<'a>],
    ) -> Result<Self::Mediation<'a>, Self::Error>;
}

/// Facade GAT for async facade patterns

pub trait AsyncFacadeGat<T: ?Sized> {
    type Facade<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn facade<'a>(&'a self, input: &'a T) -> Result<Self::Facade<'a>, Self::Error>;
}

/// Decorator GAT for async decorator patterns

pub trait AsyncDecoratorGat<T: ?Sized> {
    type Decoration<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn decorate<'a>(&'a self, input: &'a T) -> Result<Self::Decoration<'a>, Self::Error>;
}

/// Wrapper GAT for async wrapper patterns

pub trait AsyncWrapperGat<T: ?Sized> {
    type Wrapper<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn wrap<'a>(&'a self, input: &'a T) -> Result<Self::Wrapper<'a>, Self::Error>;
}

/// Chain GAT for async chain of responsibility

pub trait AsyncChainGat<T: ?Sized> {
    type Link<'a>
    where
        Self: 'a,
        T: 'a;
    type Chain<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn chain<'a>(
        &'a self,
        links: &'a [Self::Link<'a>],
    ) -> Result<Self::Chain<'a>, Self::Error>;
}

/// Proxy GAT for async proxy patterns

pub trait AsyncProxyGat<T: ?Sized> {
    type Proxy<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn proxy<'a>(&'a self, input: &'a T) -> Result<Self::Proxy<'a>, Self::Error>;
}

/// Template GAT for async template method patterns

pub trait AsyncTemplateGat<T: ?Sized> {
    type Template<'a>
    where
        Self: 'a,
        T: 'a;
    type Step<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn template<'a>(
        &'a self,
        steps: &'a [Self::Step<'a>],
    ) -> Result<Self::Template<'a>, Self::Error>;
}

/// Strategy GAT for async strategy patterns

pub trait AsyncStrategyGat<T: ?Sized> {
    type Strategy<'a>
    where
        Self: 'a,
        T: 'a;
    type Context<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn strategy<'a>(
        &'a self,
        context: Self::Context<'a>,
    ) -> Result<Self::Strategy<'a>, Self::Error>;
}

/// State GAT for async state patterns

pub trait AsyncStateGat<T: ?Sized> {
    type State<'a>
    where
        Self: 'a,
        T: 'a;
    type Transition<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn transition<'a>(
        &'a self,
        current_state: Self::State<'a>,
    ) -> Result<Self::Transition<'a>, Self::Error>;
}

/// Visitor GAT for async visitor patterns

pub trait AsyncVisitorGat<T: ?Sized> {
    type Visit<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn visit<'a>(&'a self, element: &'a T) -> Result<Self::Visit<'a>, Self::Error>;
}

/// Command GAT for async command patterns

pub trait AsyncCommandGat<T: ?Sized> {
    type Command<'a>
    where
        Self: 'a,
        T: 'a;
    type Result<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;
    async fn execute_command<'a>(&'a self, command: Self::Command<'a>) -> Self::Result<'a>;
}

/// Memento GAT for async memento patterns

pub trait AsyncMementoGat<T: ?Sized> {
    type Memento<'a>
    where
        Self: 'a,
        T: 'a;
    type Originator<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn save<'a>(
        &'a self,
        originator: Self::Originator<'a>,
    ) -> Result<Self::Memento<'a>, Self::Error>;
    async fn restore<'a>(
        &'a self,
        memento: Self::Memento<'a>,
    ) -> Result<Self::Originator<'a>, Self::Error>;
}

/// Interpreter GAT for async interpreter patterns

pub trait AsyncInterpreterGat<T: ?Sized> {
    type Interpretation<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn interpret<'a>(&'a self, input: &'a T)
    -> Result<Self::Interpretation<'a>, Self::Error>;
}

/// Flyweight GAT for async flyweight patterns

pub trait AsyncFlyweightGat<T: ?Sized> {
    type Flyweight<'a>
    where
        Self: 'a,
        T: 'a;
    type IntrinsicState<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn create_flyweight<'a>(
        &'a self,
        state: Self::IntrinsicState<'a>,
    ) -> Result<Self::Flyweight<'a>, Self::Error>;
}

/// Builder GAT for complex async object construction

pub trait AsyncComplexBuilderGat<T: ?Sized> {
    type BuilderState<'a>
    where
        Self: 'a,
        T: 'a;
    type BuildResult<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn build_complex<'a>(
        &'a self,
        initial_state: Self::BuilderState<'a>,
    ) -> Result<Self::BuildResult<'a>, Self::Error>;
}

/// Prototype GAT for async prototype patterns

pub trait AsyncPrototypeGat<T: ?Sized> {
    type Prototype<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn clone_prototype<'a>(
        &'a self,
        original: &'a T,
    ) -> Result<Self::Prototype<'a>, Self::Error>;
}

/// Singleton GAT for async singleton patterns with lifetime management

pub trait AsyncSingletonGat<T: ?Sized + 'static> {
    type Instance<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn get_instance<'a>(&'a self) -> Result<Self::Instance<'a>, Self::Error>;
}

/// Null Object GAT for async null object patterns

pub trait AsyncNullObjectGat<T: ?Sized + 'static> {
    type NullObject<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn null_object<'a>(&'a self) -> Self::NullObject<'a>;
}

/// Extension GAT for async extension patterns

pub trait AsyncExtensionGat<T: ?Sized> {
    type Extension<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn extend<'a>(&'a self, base: &'a T) -> Result<Self::Extension<'a>, Self::Error>;
}

/// Hook GAT for async hook patterns

pub trait AsyncHookGat<T: ?Sized> {
    type Hook<'a>
    where
        Self: 'a,
        T: 'a;
    type Callback<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn hook<'a>(
        &'a self,
        target: &'a T,
        callback: Self::Callback<'a>,
    ) -> Result<Self::Hook<'a>, Self::Error>;
}

/// Plugin GAT for async plugin architecture

pub trait AsyncPluginGat<T: ?Sized> {
    type Plugin<'a>
    where
        Self: 'a,
        T: 'a;
    type Interface<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn load_plugin<'a>(
        &'a self,
        interface: Self::Interface<'a>,
    ) -> Result<Self::Plugin<'a>, Self::Error>;
}

/// Module GAT for async module systems

pub trait AsyncModuleGat<T: ?Sized> {
    type Module<'a>
    where
        Self: 'a,
        T: 'a;
    type Export<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn load_module<'a>(&'a self, path: &'a T) -> Result<Self::Module<'a>, Self::Error>;
}

/// System GAT for async system-level operations

pub trait AsyncSystemGat<T: ?Sized> {
    type System<'a>
    where
        Self: 'a,
        T: 'a;
    type Component<'a>
    where
        Self: 'a,
        T: 'a;

    type Error: std::error::Error;

    async fn system_operation<'a>(
        &'a self,
        component: Self::Component<'a>,
    ) -> Result<Self::System<'a>, Self::Error>;
}

/// Utility functions for working with GATs
pub mod utils {
    use super::*;

    /// Helper function to create a boxed future from a GAT operation
    pub fn box_future<'a, F, T>(future: F) -> Pin<Box<dyn Future<Output = T> + Send + 'a>>
    where
        F: Future<Output = T> + Send + 'a,
    {
        Box::pin(future)
    }

    /// Helper for lifetime-erased GAT operations
    pub trait LifetimeErased<T> {
        type Erased;
        fn erase_lifetime(self) -> Self::Erased;
    }

    /// GAT-based async result wrapper
    pub struct AsyncResult<T, E> {
        _phantom: PhantomData<(T, E)>,
    }

    impl<T, E> AsyncResult<T, E> {
        pub const fn new() -> Self {
            Self {
                _phantom: PhantomData,
            }
        }
    }
}
