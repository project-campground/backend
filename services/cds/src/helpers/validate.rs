#[macro_export]
macro_rules! validate_length {
    ($name: ident in $from: literal..$to: literal) => {
        if $name.len() < $from || $name.len() > $to {
            return Err(XRPCError::BadRequest(format!(
                "Expected '{}' property to be a string of length from {} to {} characters",
                stringify! { $name },
                $from,
                $to
            )));
        }
    };
    ($name: ident in ..$to: literal) => {
        if $name.len() > $to {
            return Err(XRPCError::BadRequest(format!(
                "Expected '{}' property to be a string of max length {} characters",
                stringify! { $name },
                $to
            )));
        }
    };
    ($name: ident? in $from: literal .. $to: literal) => {
        if let Some(value) = $name
            && (value.len() < $from || value.len() > $to)
        {
            return Err(XRPCError::BadRequest(format!(
                "Expected '{}' property to be a string of length from {} to {} characters",
                stringify! { $name },
                $from,
                $to
            )));
        }
    };
    ($name: ident? in ..$to: literal) => {
        if let Some(value) = $name
            && (value.len() > $to)
        {
            return Err(XRPCError::BadRequest(format!(
                "Expected '{}' property to be a string of max length {} characters",
                stringify! { $name },
                $to
            )));
        }
    };
    ($name: ident?[] in ..$to: literal) => {
        if let Some(value) = $name
            && (!value.iter().any(|item| item.len() < $to))
        {
            return Err(XRPCError::BadRequest(format!(
                "Expected '{}' property to be an array consisting of strings with max length of {} characters",
                stringify! { $name },
                $to
            )));
        }
    };
}
