//! Positional internal records, with named Rust fields and typed client decoding.
//! The fresh-deployment schema is recorded in config/record-schemas.json.
#[macro_export]
macro_rules! compact_record {
 ($(#[$meta:meta])* $vis:vis struct $name:ident {$( $(#[$fieldmeta:meta])* $fieldvis:vis $field:ident : $ty:ty),* $(,)?}) => {
  $(#[$meta])* $vis struct $name {$( $(#[$fieldmeta])* $fieldvis $field:$ty),*}
  impl soroban_sdk::TryFromVal<soroban_sdk::Env,soroban_sdk::Val> for $name {
   type Error=soroban_sdk::ConversionError;
   fn try_from_val(env:&soroban_sdk::Env,val:&soroban_sdk::Val)->Result<Self,Self::Error>{
    use soroban_sdk::EnvBase;
    const N:usize=[$(stringify!($field)),*].len();
    let vec:soroban_sdk::VecObject=(*val).try_into().map_err(|_|soroban_sdk::ConversionError)?;
    let mut values=[soroban_sdk::Val::VOID.to_val();N];
    env.vec_unpack_to_slice(vec,&mut values).map_err(|_|soroban_sdk::ConversionError)?;
    let [$($field),*]=values;
    Ok(Self{$($field:<$ty as soroban_sdk::TryFromVal<_,_>>::try_from_val(env,&$field).map_err(|_|soroban_sdk::ConversionError)?),*})
   }
  }
  impl soroban_sdk::TryFromVal<soroban_sdk::Env,$name> for soroban_sdk::Val {
   type Error=soroban_sdk::ConversionError;
   fn try_from_val(env:&soroban_sdk::Env,val:&$name)->Result<Self,Self::Error>{
    use soroban_sdk::{IntoVal,EnvBase};
    const N:usize=[$(stringify!($field)),*].len();
    let values:[soroban_sdk::Val;N]=[$(val.$field.into_val(env)),*];
    Ok(env.vec_new_from_slice(&values).map_err(|_|soroban_sdk::ConversionError)?.into())
   }
  }
  impl soroban_sdk::TryFromVal<soroban_sdk::Env,&$name> for soroban_sdk::Val {
   type Error=soroban_sdk::ConversionError;
   fn try_from_val(env:&soroban_sdk::Env,val:&&$name)->Result<Self,Self::Error>{<Self as soroban_sdk::TryFromVal<_, $name>>::try_from_val(env,*val)}
  }
 };
}
