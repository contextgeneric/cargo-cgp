//! The leaf that every shipped context wires, for the plain data that belongs to no context.

use crate::diagnosis::cause::HasLeafType;
use crate::diagnosis::leaf::Leaf;

/// Names the real leaf where no context is at hand, as in `Causes<RealLeaf>`. It only fixes the
/// type, and wires no component.
pub enum RealLeaf {}

impl HasLeafType for RealLeaf {
    type Leaf = Leaf;
}
