//! Portable algorithms used by the Peak mod and by native engine integrations.
//!
//! This crate deliberately has no allocator, threading, GPU, or Horizon dependency.  It is
//! usable on 32-bit and 64-bit targets; a native Android plugin still needs a matching game
//! process and SDK.
#![forbid(unsafe_code)]

pub mod batching;
pub mod border;
pub mod culling;
pub mod greedy;
pub mod gpu;
pub mod hiz;
pub mod instancing;
pub mod lighting;
pub mod lod;
pub mod lookup;
pub mod mipmap;
pub mod morton;
pub mod math;
pub mod octree;
pub mod pool;
pub mod random_tick;
pub mod scheduler;
pub mod serialization;
pub mod shadow;
pub mod soa;
pub mod streaming;
pub mod texture;
pub mod vertex;
pub mod worldgen;

pub use greedy::{mesh_section, Mesh, Quad, Voxel, VoxelSection};
pub use math::{distance_squared, Aabb, Frustum, Vec3};
