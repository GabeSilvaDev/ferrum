use async_trait::async_trait;
use laravel::model::{create, update};

use crate::models::Customer;

pub struct CustomerData {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
}

#[async_trait]
pub trait CustomerRepository: Send + Sync {
    async fn all(&self) -> laravel::Result<Vec<Customer>>;
    async fn find(&self, id: i64) -> laravel::Result<Option<Customer>>;
    async fn create(&self, data: CustomerData) -> laravel::Result<Customer>;
    async fn update(&self, id: i64, data: CustomerData) -> laravel::Result<Option<Customer>>;
    async fn delete(&self, id: i64) -> laravel::Result<bool>;
    async fn find_by_email(&self, email: &str) -> laravel::Result<Option<Customer>>;
}

pub struct PostgresCustomerRepository;

#[async_trait]
impl CustomerRepository for PostgresCustomerRepository {
    async fn all(&self) -> laravel::Result<Vec<Customer>> {
        Customer::all().await
    }

    async fn find(&self, id: i64) -> laravel::Result<Option<Customer>> {
        Customer::find(id).await
    }

    async fn create(&self, data: CustomerData) -> laravel::Result<Customer> {
        create!(Customer {
            name: data.name,
            email: data.email,
            phone: data.phone
        })
        .await
    }

    async fn update(&self, id: i64, data: CustomerData) -> laravel::Result<Option<Customer>> {
        let Some(mut customer) = Customer::find(id).await? else {
            return Ok(None);
        };

        update!(customer {
            name: data.name,
            email: data.email,
            phone: data.phone
        })
        .await?;

        Ok(Some(customer))
    }

    async fn delete(&self, id: i64) -> laravel::Result<bool> {
        Ok(Customer::destroy([id]).await? > 0)
    }

    async fn find_by_email(&self, email: &str) -> laravel::Result<Option<Customer>> {
        Customer::query().filter(Customer::email.eq(email)).first().await
    }
}
