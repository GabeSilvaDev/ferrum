use std::sync::Arc;

use laravel::validation::invalid;

use crate::models::Customer;
use crate::repositories::{CustomerData, CustomerRepository};

pub struct CustomerService {
    customers: Arc<dyn CustomerRepository>,
}

impl CustomerService {
    pub fn new(customers: Arc<dyn CustomerRepository>) -> Self {
        Self { customers }
    }

    pub async fn list(&self) -> laravel::Result<Vec<Customer>> {
        self.customers.all().await
    }

    pub async fn find(&self, id: i64) -> laravel::Result<Option<Customer>> {
        self.customers.find(id).await
    }

    pub async fn create(&self, data: CustomerData) -> laravel::Result<Customer> {
        let data = normalize(data);
        self.ensure_email_is_free(&data.email, None).await?;
        self.customers.create(data).await
    }

    pub async fn update(&self, id: i64, data: CustomerData) -> laravel::Result<Option<Customer>> {
        let data = normalize(data);
        self.ensure_email_is_free(&data.email, Some(id)).await?;
        self.customers.update(id, data).await
    }

    pub async fn delete(&self, id: i64) -> laravel::Result<bool> {
        self.customers.delete(id).await
    }

    async fn ensure_email_is_free(&self, email: &str, except: Option<i64>) -> laravel::Result<()> {
        let owner = self.customers.find_by_email(email).await?;

        if owner.is_some_and(|customer| Some(customer.id) != except) {
            invalid!(email => "This email is already in use.");
        }

        Ok(())
    }
}

fn normalize(data: CustomerData) -> CustomerData {
    CustomerData {
        name: data.name.trim().to_owned(),
        email: normalize_email(&data.email),
        phone: normalize_phone(data.phone),
    }
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn normalize_phone(phone: Option<String>) -> Option<String> {
    phone
        .map(|phone| phone.trim().to_owned())
        .filter(|phone| !phone.is_empty())
}
