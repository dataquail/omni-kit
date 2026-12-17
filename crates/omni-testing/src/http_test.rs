use std::collections::BTreeMap;

use axum::extract::{Path, Query};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use pretty_assertions::assert_eq;
use serde::{Deserialize, Serialize};

use crate::http::{ErrorResponse, InMemoryClient};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Echo {
    id: String,
    query: BTreeMap<String, String>,
    header: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Missing {
    message: String,
}

fn router() -> Router {
    Router::new()
        .route(
            "/items/{id}",
            get(
                |Path(id): Path<String>,
                 Query(query): Query<BTreeMap<String, String>>,
                 headers: HeaderMap| async move {
                    Json(Echo {
                        id,
                        query,
                        header: headers
                            .get("x-probe")
                            .and_then(|value| value.to_str().ok())
                            .map(str::to_owned),
                    })
                },
            ),
        )
        .route("/echo", post(|body: String| async move { body }))
        .route("/empty", post(|| async {}))
        .route(
            "/missing",
            get(|| async {
                (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({"_tag": "Missing", "message": "gone"})),
                )
            }),
        )
}

#[tokio::test]
async fn fills_path_parameters_encodes_the_query_and_sends_headers() {
    let client = InMemoryClient::new(router());

    let echo: Echo = client
        .request(Method::GET, "/items/:id")
        .path("id", "a b")
        .query(&serde_json::json!({"page": 2, "name": "x&y", "skipped": null}))
        .header("x-probe", "present")
        .send()
        .await
        .unwrap();

    assert_eq!(
        echo,
        Echo {
            id: "a b".to_owned(),
            query: BTreeMap::from([
                ("name".to_owned(), "x&y".to_owned()),
                ("page".to_owned(), "2".to_owned()),
            ]),
            header: Some("present".to_owned()),
        }
    );
}

#[tokio::test]
async fn sends_a_json_payload_with_its_content_type_or_a_raw_body_as_is() {
    let client = InMemoryClient::new(router());

    let json = client
        .request(Method::POST, "/echo")
        .payload(&serde_json::json!({"a": 1}))
        .send_response()
        .await;
    assert_eq!(json.body, r#"{"a":1}"#);

    let (status, raw) = client
        .request(Method::POST, "/echo")
        .raw_body("signed=1")
        .send_raw()
        .await;
    assert_eq!((status, raw.as_str()), (200, "signed=1"));
}

#[tokio::test]
async fn an_empty_success_is_unit_and_anything_else_is_the_error_response() {
    let client = InMemoryClient::new(router());

    assert_eq!(
        client.request(Method::POST, "/empty").send_empty().await,
        Ok(())
    );
    let error = client
        .request(Method::GET, "/missing")
        .send_empty()
        .await
        .unwrap_err();
    assert_eq!(error.status, 404);
}

#[tokio::test]
async fn decodes_an_error_whose_status_and_tag_match() {
    let client = InMemoryClient::new(router());
    let error = client
        .request(Method::GET, "/missing")
        .label("missing")
        .send::<Echo>()
        .await
        .unwrap_err();

    assert_eq!(
        error.decode_tagged::<Missing>("Missing", 404),
        Some(Missing {
            message: "gone".to_owned()
        })
    );
    assert_eq!(error.decode_tagged::<Missing>("Missing", 409), None);
    assert_eq!(error.decode_tagged::<Missing>("Other", 404), None);
    assert_eq!(
        ErrorResponse {
            status: 404,
            body: "not json".to_owned()
        }
        .decode_tagged::<Missing>("Missing", 404),
        None
    );
}
