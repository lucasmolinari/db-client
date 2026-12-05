# Own the Tokio runtime in the application crate

Status: accepted

`db-client-app` owns the single Tokio multi-thread runtime. `db-client-drivers` is runtime-agnostic: it never creates, owns, or drops a runtime. A driver value is created and used on the caller's runtime, so the app spawns the work and the driver only supplies futures and handles.

The `Driver` trait methods return futures instead of blocking so a driver can be used on any runtime the caller chooses. A driver that owns a runtime would force the trait to accept a handle, to block inside `async fn`, or to spawn internally, all of which make the driver harder to compose and contradict the trait's future-returning shape.

`db-client-drivers` owning a runtime was rejected because the driver has no work to do outside a caller's request: opening a connection, running a query, and cancelling a query are all initiated by the app. The runtime that makes progress on those futures belongs to the component that starts them.

This record amends [0004](0004-postgresql-driver-and-pool.md), which assigned the runtime to the driver crate. The choice of `tokio-postgres` and dedicated connections without a pool is unchanged.
