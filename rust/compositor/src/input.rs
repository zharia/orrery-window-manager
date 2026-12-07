//! Hardware-derived input device inventory for the compositor bootstrap.
//!
//! This module records only device capabilities reported by libinput. It does
//! not imply that events are routed to Wayland clients; that requires scene and
//! focus policy and is deliberately a separate implementation step.

use std::collections::BTreeMap;

/// Input capabilities reported by one connected libinput device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceCapabilities {
    pub keyboard: bool,
    pub pointer: bool,
    pub touch: bool,
}

/// Aggregate capabilities across all currently connected devices.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputCapabilities {
    pub devices: usize,
    pub keyboards: usize,
    pub pointers: usize,
    pub touchscreens: usize,
}

#[derive(Debug, Default)]
pub struct InputDeviceRegistry {
    devices: BTreeMap<String, DeviceCapabilities>,
}

impl InputDeviceRegistry {
    /// Insert or replace a device snapshot, keyed by libinput's live device ID.
    pub fn add(&mut self, id: String, capabilities: DeviceCapabilities) {
        self.devices.insert(id, capabilities);
    }

    /// Remove a device snapshot. Returns whether the ID was present.
    pub fn remove(&mut self, id: &str) -> bool {
        self.devices.remove(id).is_some()
    }

    /// Return a deterministic aggregate of the currently connected devices.
    pub fn capabilities(&self) -> InputCapabilities {
        let mut result = InputCapabilities {
            devices: self.devices.len(),
            ..InputCapabilities::default()
        };

        for capabilities in self.devices.values() {
            if capabilities.keyboard {
                result.keyboards += 1;
            }
            if capabilities.pointer {
                result.pointers += 1;
            }
            if capabilities.touch {
                result.touchscreens += 1;
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::{DeviceCapabilities, InputDeviceRegistry};

    #[test]
    fn aggregates_capabilities_across_independent_devices() {
        let mut registry = InputDeviceRegistry::default();
        registry.add(
            "keyboard".to_owned(),
            DeviceCapabilities {
                keyboard: true,
                ..DeviceCapabilities::default()
            },
        );
        registry.add(
            "touchpad".to_owned(),
            DeviceCapabilities {
                pointer: true,
                touch: true,
                ..DeviceCapabilities::default()
            },
        );

        assert_eq!(
            registry.capabilities(),
            super::InputCapabilities {
                devices: 2,
                keyboards: 1,
                pointers: 1,
                touchscreens: 1,
            }
        );
    }

    #[test]
    fn removing_device_recomputes_capabilities_without_stale_state() {
        let mut registry = InputDeviceRegistry::default();
        registry.add(
            "combo".to_owned(),
            DeviceCapabilities {
                keyboard: true,
                pointer: true,
                touch: true,
            },
        );

        assert!(registry.remove("combo"));
        assert!(!registry.remove("combo"));
        assert_eq!(registry.capabilities(), super::InputCapabilities::default());
    }

    #[test]
    fn replacing_device_id_replaces_its_capability_snapshot() {
        let mut registry = InputDeviceRegistry::default();
        registry.add(
            "reused-id".to_owned(),
            DeviceCapabilities {
                keyboard: true,
                ..DeviceCapabilities::default()
            },
        );
        registry.add(
            "reused-id".to_owned(),
            DeviceCapabilities {
                pointer: true,
                ..DeviceCapabilities::default()
            },
        );

        assert_eq!(
            registry.capabilities(),
            super::InputCapabilities {
                devices: 1,
                keyboards: 0,
                pointers: 1,
                touchscreens: 0,
            }
        );
    }
}
