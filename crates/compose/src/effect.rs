//! Minimal effect graph nodes for `CompositionEffectFactory`: the compositor only needs to be
//! told which Direct2D effect it is and what its properties are.
use windows::core::*;
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectSource_Impl, IGraphicsEffect_Impl};
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::System::WinRT::Graphics::Direct2D::*;

pub enum Value {
    F32(f32),
    U32(u32),
    Bool(bool),
    Matrix5x4([f32; 20]),
}

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
pub struct Effect {
    id: GUID,
    values: Vec<Value>,
    source: IGraphicsEffectSource,
}

impl Effect {
    pub fn saturation(source: IGraphicsEffectSource, amount: f32) -> IGraphicsEffect {
        Effect { id: CLSID_D2D1Saturation, values: vec![Value::F32(amount)], source }.into()
    }
    pub fn blur(source: IGraphicsEffectSource, sigma: f32) -> IGraphicsEffect {
        // Deviation, optimisation (balanced), border (hard: no transparent edge creeping in).
        Effect { id: CLSID_D2D1GaussianBlur, values: vec![Value::F32(sigma), Value::U32(1), Value::U32(1)], source }.into()
    }
    pub fn color_matrix(source: IGraphicsEffectSource, matrix: [f32; 20]) -> IGraphicsEffect {
        // CompositionEffectFactory requires all 3 ColorMatrix properties:
        // 0 = 5x4 color matrix, 1 = D2D1_COLORMATRIX_ALPHA_MODE_PREMULTIPLIED (1), 2 = clamp output.
        Effect { id: CLSID_D2D1ColorMatrix, values: vec![Value::Matrix5x4(matrix), Value::U32(1), Value::Bool(false)], source }.into()
    }
    /// Multi-stage vibrant optical backdrop for macOS-style Liquid Glass.
    pub fn liquid_backdrop(source: IGraphicsEffectSource, dark: bool) -> IGraphicsEffect {
        let sat = Effect::saturation(source, if dark { 1.92 } else { 1.68 });
        let sat_src: IGraphicsEffectSource = sat.cast().expect("Effect implements IGraphicsEffectSource");
        let (c, b, b_blue) = if dark { (1.08, -0.015, -0.005) } else { (1.05, 0.035, 0.035) };
        let matrix = [c, 0.0, 0.0, 0.0, 0.0, c, 0.0, 0.0, 0.0, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0, b, b, b_blue, 0.0];
        Effect::color_matrix(sat_src, matrix)
    }
}

impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(HSTRING::new())
    }
    fn SetName(&self, _: &HSTRING) -> Result<()> {
        Ok(())
    }
}
impl IGraphicsEffectSource_Impl for Effect_Impl {}
impl IGraphicsEffectD2D1Interop_Impl for Effect_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(self.id)
    }
    fn GetNamedPropertyMapping(&self, _: &PCWSTR, _: *mut u32, _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> {
        Err(E_INVALIDARG.into())
    }
    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(self.values.len() as u32)
    }
    fn GetProperty(&self, i: u32) -> Result<IPropertyValue> {
        match self.values.get(i as usize) {
            Some(Value::F32(v)) => PropertyValue::CreateSingle(*v)?.cast(),
            Some(Value::U32(v)) => PropertyValue::CreateUInt32(*v)?.cast(),
            Some(Value::Bool(v)) => PropertyValue::CreateBoolean(*v)?.cast(),
            Some(Value::Matrix5x4(m)) => PropertyValue::CreateSingleArray(m)?.cast(),
            None => Err(E_INVALIDARG.into()),
        }
    }
    fn GetSource(&self, _: u32) -> Result<IGraphicsEffectSource> {
        Ok(self.source.clone())
    }
    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}
