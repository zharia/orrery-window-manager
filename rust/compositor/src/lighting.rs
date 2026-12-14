//! Renderer-independent world illumination and atmosphere contracts.
//!
//! This module describes the light arriving at scene geometry. It deliberately
//! contains no GPU handles, shader uniforms, or renderer-specific state.

/// Directional sunlight. Direction points from the shaded point toward the sun.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunLight {
    pub direction_to_light: [f32; 3],
    /// Photopic illuminance at a surface normal to the light, in lux.
    pub illuminance_lux: f32,
    /// Linear RGB chromaticity multiplier; intensity remains in lux.
    pub color: [f32; 3],
    /// Apparent angular diameter, in degrees.
    pub angular_diameter_degrees: f32,
}

/// Low-frequency sky and ground contribution used for diffuse image-based light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyIllumination {
    /// Linear RGB sky radiance in W/(sr·m²), sampled toward zenith.
    pub zenith_radiance: [f32; 3],
    /// Linear RGB sky radiance in W/(sr·m²), sampled toward the horizon.
    pub horizon_radiance: [f32; 3],
    /// Linear RGB ground irradiance in W/m².
    pub ground_irradiance: [f32; 3],
    /// Multiplier for the sky/ground contribution, independent of sun intensity.
    pub intensity: f32,
}

/// Participating-medium coefficients for atmospheric perspective and fog.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Atmosphere {
    /// Rayleigh scattering coefficients per metre, RGB approximation.
    pub rayleigh_scattering_per_metre: [f32; 3],
    /// Mie scattering coefficient per metre.
    pub mie_scattering_per_metre: f32,
    /// Henyey–Greenstein anisotropy; negative is back-scattering, positive forward.
    pub mie_anisotropy: f32,
    /// Exponential density scale height in metres.
    pub density_scale_height_metres: f32,
    /// Additional homogeneous fog extinction coefficient per metre.
    pub fog_extinction_per_metre: f32,
}

/// A complete environment-lighting state, independent of camera exposure.
///
/// Sun, sky, ground bounce and atmosphere are separate contributors. Weather
/// and time-of-day systems should produce this state rather than recolouring
/// materials or baking illumination into their albedo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldLighting {
    pub sun: SunLight,
    pub sky: SkyIllumination,
    pub atmosphere: Atmosphere,
    /// Exposure compensation in EV relative to the renderer's calibrated meter.
    pub exposure_ev: f32,
    /// Rotation of the environment map around world up, in radians.
    pub environment_rotation_radians: f32,
}

impl WorldLighting {
    /// A restrained neutral daylight state suitable for renderer bring-up.
    /// Production environments should derive these values from world state.
    pub const fn neutral_daylight() -> Self {
        Self {
            sun: SunLight {
                direction_to_light: [0.0, 0.0, 1.0],
                illuminance_lux: 20_000.0,
                color: [1.0, 0.98, 0.94],
                angular_diameter_degrees: 0.53,
            },
            sky: SkyIllumination {
                zenith_radiance: [0.42, 0.58, 0.82],
                horizon_radiance: [0.72, 0.76, 0.78],
                ground_irradiance: [0.18, 0.16, 0.13],
                intensity: 1.0,
            },
            atmosphere: Atmosphere {
                rayleigh_scattering_per_metre: [5.8e-6, 13.5e-6, 33.1e-6],
                mie_scattering_per_metre: 2.0e-6,
                mie_anisotropy: 0.76,
                density_scale_height_metres: 8_000.0,
                fog_extinction_per_metre: 0.0,
            },
            exposure_ev: 0.0,
            environment_rotation_radians: 0.0,
        }
    }

    /// Reject invalid lighting before it reaches the renderer.
    pub fn validate(&self) -> Result<(), LightingValidationError> {
        let finite = self
            .sun
            .direction_to_light
            .iter()
            .chain(self.sun.color.iter())
            .chain(self.sky.zenith_radiance.iter())
            .chain(self.sky.horizon_radiance.iter())
            .chain(self.sky.ground_irradiance.iter())
            .chain(self.atmosphere.rayleigh_scattering_per_metre.iter())
            .chain([
                &self.sun.illuminance_lux,
                &self.sun.angular_diameter_degrees,
                &self.sky.intensity,
                &self.atmosphere.mie_scattering_per_metre,
                &self.atmosphere.mie_anisotropy,
                &self.atmosphere.density_scale_height_metres,
                &self.atmosphere.fog_extinction_per_metre,
                &self.exposure_ev,
                &self.environment_rotation_radians,
            ])
            .all(|value| value.is_finite());
        if !finite {
            return Err(LightingValidationError::NonFiniteParameter);
        }

        let direction_length_squared = self
            .sun
            .direction_to_light
            .iter()
            .map(|component| component * component)
            .sum::<f32>();
        if !(0.99..=1.01).contains(&direction_length_squared) {
            return Err(LightingValidationError::SunDirectionNotNormalized);
        }
        if self.sun.illuminance_lux < 0.0
            || !(0.0..=10.0).contains(&self.sun.angular_diameter_degrees)
            || self.sky.intensity < 0.0
            || self.atmosphere.mie_scattering_per_metre < 0.0
            || !(-0.99..=0.99).contains(&self.atmosphere.mie_anisotropy)
            || self.atmosphere.density_scale_height_metres <= 0.0
            || self.atmosphere.fog_extinction_per_metre < 0.0
        {
            return Err(LightingValidationError::OutOfRange);
        }
        for channel in self
            .sun
            .color
            .iter()
            .chain(self.sky.zenith_radiance.iter())
            .chain(self.sky.horizon_radiance.iter())
            .chain(self.sky.ground_irradiance.iter())
            .chain(self.atmosphere.rayleigh_scattering_per_metre.iter())
        {
            if *channel < 0.0 {
                return Err(LightingValidationError::NegativeRadiometricValue);
            }
        }
        if !(-16.0..=16.0).contains(&self.exposure_ev) {
            return Err(LightingValidationError::OutOfRange);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingValidationError {
    NonFiniteParameter,
    SunDirectionNotNormalized,
    NegativeRadiometricValue,
    OutOfRange,
}

impl std::fmt::Display for LightingValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NonFiniteParameter => {
                write!(formatter, "world lighting contains a non-finite parameter")
            }
            Self::SunDirectionNotNormalized => {
                write!(formatter, "sun direction must be normalized")
            }
            Self::NegativeRadiometricValue => {
                write!(formatter, "radiometric values cannot be negative")
            }
            Self::OutOfRange => write!(
                formatter,
                "world lighting parameter is outside its valid range"
            ),
        }
    }
}

impl std::error::Error for LightingValidationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_daylight_is_valid() {
        WorldLighting::neutral_daylight().validate().unwrap();
    }

    #[test]
    fn sun_direction_must_be_normalized() {
        let mut lighting = WorldLighting::neutral_daylight();
        lighting.sun.direction_to_light = [0.0, 0.0, 2.0];
        assert_eq!(
            lighting.validate(),
            Err(LightingValidationError::SunDirectionNotNormalized)
        );
    }

    #[test]
    fn negative_sky_radiance_is_rejected() {
        let mut lighting = WorldLighting::neutral_daylight();
        lighting.sky.zenith_radiance[1] = -0.1;
        assert_eq!(
            lighting.validate(),
            Err(LightingValidationError::NegativeRadiometricValue)
        );
    }

    #[test]
    fn invalid_atmospheric_anisotropy_is_rejected() {
        let mut lighting = WorldLighting::neutral_daylight();
        lighting.atmosphere.mie_anisotropy = 1.0;
        assert_eq!(
            lighting.validate(),
            Err(LightingValidationError::OutOfRange)
        );
    }
}
