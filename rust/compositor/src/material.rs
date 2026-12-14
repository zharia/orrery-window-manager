//! Renderer-independent material contracts for the ORRERY scene.
//!
//! Values are authored in linear-light space after import. Texture asset IDs
//! are stable logical identifiers; backend-specific handles never enter this
//! module. The renderer translates these descriptors into its own resources.

/// The surface's compositing behaviour. Transmission is independent of alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OpacityMode {
    Opaque,
    Masked { cutoff: f32 },
    Blended,
}

/// Semantic material role. Roles provide calibrated starting points, not
/// hard-coded shader behaviour; every material remains explicitly editable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialRole {
    ApplicationContent,
    WorkspaceSubstrate,
    MetallicFacetEdge,
    CeramicFacetEdge,
    CreaseGroove,
    Bedrock,
    Soil,
    Water,
    Vegetation,
    Glass,
}

/// Logical texture references. All maps except base colour are linear data.
/// Channel packing is deliberately explicit rather than inferred by a shader.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaterialTextures {
    pub base_color_srgb: Option<String>,
    pub normal_linear: Option<String>,
    pub metallic_roughness_linear: Option<String>,
    pub ambient_occlusion_linear: Option<String>,
    pub height_linear: Option<String>,
    pub emissive_srgb: Option<String>,
    pub opacity_linear: Option<String>,
}

/// Material response model. Application content is unlit so scene lighting
/// cannot wash out or recolour the client's own pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadingModel {
    Unlit,
    MetallicRoughness,
}

/// Metallic-roughness material descriptor.
///
/// base_color and emissive are linear RGB values. roughness is the perceptual
/// microfacet roughness input; metallic is the metalness weight.
/// height_scale_metres is a bounded relief amplitude and must never be used
/// to change canonical facet or hinge geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub role: MaterialRole,
    pub shading_model: ShadingModel,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 3],
    pub normal_strength: f32,
    pub height_scale_metres: f32,
    pub ambient_occlusion_strength: f32,
    pub index_of_refraction: Option<f32>,
    pub transmission: f32,
    pub clearcoat: f32,
    pub clearcoat_roughness: f32,
    pub opacity: OpacityMode,
    pub textures: MaterialTextures,
}

impl Material {
    /// Create a calibrated material for one of ORRERY's documented surface roles.
    pub fn for_role(role: MaterialRole) -> Self {
        let mut material = Self {
            role,
            shading_model: ShadingModel::MetallicRoughness,
            base_color: [0.018, 0.034, 0.052, 1.0],
            metallic: 0.0,
            roughness: 0.68,
            emissive: [0.0; 3],
            normal_strength: 0.18,
            height_scale_metres: 0.0005,
            ambient_occlusion_strength: 0.22,
            index_of_refraction: None,
            transmission: 0.0,
            clearcoat: 0.0,
            clearcoat_roughness: 0.24,
            opacity: OpacityMode::Opaque,
            textures: MaterialTextures::default(),
        };
        match role {
            MaterialRole::ApplicationContent => {
                material.shading_model = ShadingModel::Unlit;
                material.base_color = [1.0, 1.0, 1.0, 1.0];
                material.roughness = 1.0;
                material.normal_strength = 0.0;
                material.height_scale_metres = 0.0;
                material.ambient_occlusion_strength = 0.0;
            }
            MaterialRole::WorkspaceSubstrate => {}
            MaterialRole::MetallicFacetEdge => {
                material.base_color = [0.16, 0.21, 0.24, 1.0];
                material.metallic = 0.82;
                material.roughness = 0.32;
                material.normal_strength = 0.35;
                material.ambient_occlusion_strength = 0.3;
                material.height_scale_metres = 0.0;
            }
            MaterialRole::CeramicFacetEdge => {
                material.base_color = [0.22, 0.27, 0.29, 1.0];
                material.roughness = 0.52;
                material.normal_strength = 0.24;
                material.height_scale_metres = 0.0002;
            }
            MaterialRole::CreaseGroove => {
                material.base_color = [0.006, 0.012, 0.018, 1.0];
                material.roughness = 0.82;
                material.normal_strength = 0.0;
                material.height_scale_metres = 0.0;
                material.ambient_occlusion_strength = 0.0;
            }
            MaterialRole::Bedrock => {
                material.base_color = [0.12, 0.105, 0.09, 1.0];
                material.roughness = 0.9;
                material.normal_strength = 0.72;
                material.height_scale_metres = 0.012;
                material.ambient_occlusion_strength = 0.38;
            }
            MaterialRole::Soil => {
                material.base_color = [0.095, 0.061, 0.035, 1.0];
                material.roughness = 0.96;
                material.normal_strength = 0.82;
                material.height_scale_metres = 0.008;
                material.ambient_occlusion_strength = 0.32;
            }
            MaterialRole::Water => {
                material.base_color = [0.025, 0.09, 0.12, 1.0];
                material.roughness = 0.12;
                material.index_of_refraction = Some(1.333);
                material.transmission = 0.94;
                material.normal_strength = 0.5;
                material.height_scale_metres = 0.0;
                material.ambient_occlusion_strength = 0.0;
            }
            MaterialRole::Vegetation => {
                material.base_color = [0.045, 0.12, 0.035, 1.0];
                material.roughness = 0.86;
                material.normal_strength = 0.62;
                material.height_scale_metres = 0.001;
                material.ambient_occlusion_strength = 0.2;
            }
            MaterialRole::Glass => {
                material.base_color = [0.78, 0.88, 0.94, 1.0];
                material.roughness = 0.06;
                material.index_of_refraction = Some(1.5);
                material.transmission = 1.0;
                material.normal_strength = 0.0;
                material.height_scale_metres = 0.0;
                material.ambient_occlusion_strength = 0.0;
            }
        }
        material
    }

    /// Validate all numeric parameters before they cross the renderer boundary.
    pub fn validate(&self) -> Result<(), MaterialValidationError> {
        let finite = self
            .base_color
            .iter()
            .chain(self.emissive.iter())
            .chain(
                [
                    &self.metallic,
                    &self.roughness,
                    &self.normal_strength,
                    &self.height_scale_metres,
                    &self.ambient_occlusion_strength,
                    &self.transmission,
                    &self.clearcoat,
                    &self.clearcoat_roughness,
                ]
                .into_iter(),
            )
            .all(|value| value.is_finite());
        if !finite {
            return Err(MaterialValidationError::NonFiniteParameter);
        }
        if self.base_color.iter().any(|v| !(0.0..=1.0).contains(v))
            || self.emissive.iter().any(|v| *v < 0.0)
        {
            return Err(MaterialValidationError::InvalidColour);
        }
        for (name, value) in [
            ("metallic", self.metallic),
            ("roughness", self.roughness),
            ("normal_strength", self.normal_strength),
            (
                "ambient_occlusion_strength",
                self.ambient_occlusion_strength,
            ),
            ("transmission", self.transmission),
            ("clearcoat", self.clearcoat),
            ("clearcoat_roughness", self.clearcoat_roughness),
        ] {
            if !(0.0..=1.0).contains(&value) {
                return Err(MaterialValidationError::OutOfRange(name));
            }
        }
        if self.height_scale_metres < 0.0 || self.height_scale_metres > 0.05 {
            return Err(MaterialValidationError::OutOfRange("height_scale_metres"));
        }
        if let Some(ior) = self.index_of_refraction {
            if !ior.is_finite() {
                return Err(MaterialValidationError::NonFiniteParameter);
            }
            if !(1.0..=3.0).contains(&ior) {
                return Err(MaterialValidationError::OutOfRange("index_of_refraction"));
            }
        }
        if let OpacityMode::Masked { cutoff } = self.opacity {
            if !cutoff.is_finite() {
                return Err(MaterialValidationError::NonFiniteParameter);
            }
            if !(0.0..=1.0).contains(&cutoff) {
                return Err(MaterialValidationError::OutOfRange("opacity_cutoff"));
            }
        }
        if self.transmission > 0.0 && self.index_of_refraction.is_none() {
            return Err(MaterialValidationError::TransmissionRequiresIor);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialValidationError {
    NonFiniteParameter,
    InvalidColour,
    OutOfRange(&'static str),
    TransmissionRequiresIor,
}

impl std::fmt::Display for MaterialValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NonFiniteParameter => {
                write!(formatter, "material contains a non-finite parameter")
            }
            Self::InvalidColour => write!(formatter, "material colour is outside its valid range"),
            Self::OutOfRange(name) => write!(
                formatter,
                "material parameter '{name}' is outside its valid range"
            ),
            Self::TransmissionRequiresIor => write!(
                formatter,
                "transmission requires an explicit index of refraction"
            ),
        }
    }
}

impl std::error::Error for MaterialValidationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_surface_role_has_a_valid_material() {
        for role in [
            MaterialRole::ApplicationContent,
            MaterialRole::WorkspaceSubstrate,
            MaterialRole::MetallicFacetEdge,
            MaterialRole::CeramicFacetEdge,
            MaterialRole::CreaseGroove,
            MaterialRole::Bedrock,
            MaterialRole::Soil,
            MaterialRole::Water,
            MaterialRole::Vegetation,
            MaterialRole::Glass,
        ] {
            Material::for_role(role).validate().unwrap();
        }
    }

    #[test]
    fn application_content_is_unlit_and_has_no_surface_displacement() {
        let material = Material::for_role(MaterialRole::ApplicationContent);
        assert_eq!(material.shading_model, ShadingModel::Unlit);
        assert_eq!(material.base_color, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(material.normal_strength, 0.0);
        assert_eq!(material.height_scale_metres, 0.0);
        assert_eq!(material.ambient_occlusion_strength, 0.0);
        material.validate().unwrap();
    }

    #[test]
    fn transmission_requires_an_explicit_ior() {
        let mut material = Material::for_role(MaterialRole::WorkspaceSubstrate);
        material.transmission = 0.5;
        assert_eq!(
            material.validate(),
            Err(MaterialValidationError::TransmissionRequiresIor)
        );
    }

    #[test]
    fn invalid_roughness_is_rejected() {
        let mut material = Material::for_role(MaterialRole::WorkspaceSubstrate);
        material.roughness = f32::NAN;
        assert_eq!(
            material.validate(),
            Err(MaterialValidationError::NonFiniteParameter)
        );
    }

    #[test]
    fn excessive_height_cannot_displace_the_canonical_facet() {
        let mut material = Material::for_role(MaterialRole::Bedrock);
        material.height_scale_metres = 0.1;
        assert_eq!(
            material.validate(),
            Err(MaterialValidationError::OutOfRange("height_scale_metres"))
        );
    }

    #[test]
    fn water_has_explicit_dielectric_optics() {
        let water = Material::for_role(MaterialRole::Water);
        assert_eq!(water.index_of_refraction, Some(1.333));
        assert!(water.transmission > 0.9);
        water.validate().unwrap();
    }
}
