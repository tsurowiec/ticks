use laravel::console::{Console, command};
use laravel::hash::Password;
use laravel::model::{Fill, create};
use laravel::validation::{Validate, ValidationError};

use crate::models::User;

#[derive(Validate, Fill)]
#[fills(User)]
struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
}

/// Create a user who can log in.
#[command("user:create")]
async fn create_user(console: &mut Console) -> laravel::Result<u8> {
    let name = console.ask("Name").required(true).await?;
    let email = console.ask("Email address").required(true).await?;
    let password = console.password("Password").required(true).await?;

    let user = NewUser {
        name: name.trim().to_owned(),
        email: email.trim().to_lowercase(),
        password: password.into(),
    };

    match user.validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for message in errors.errors().values().flatten() {
                console.error(message);
            }

            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    let user = create!(User { ..user }).await?;

    console.success(format!("User `{}` created.", user.email));

    Ok(0)
}
