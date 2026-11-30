pub mod lab_tests;
pub mod quality_parameters;
pub mod sensory_panels;
pub mod sensory_results;

pub use lab_tests::LabTestResponse;
#[allow(unused_imports)]
pub use quality_parameters::QualityParameterResponse;
pub use sensory_panels::SensoryPanelResponse;
pub use sensory_results::SensoryResultResponse;
