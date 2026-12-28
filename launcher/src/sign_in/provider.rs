use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result, anyhow};
use openidconnect::core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata};
use openidconnect::{
    AuthorizationCode, ClientId, CsrfToken, HttpRequest, HttpResponse, IssuerUrl, Nonce,
    PkceCodeChallenge, RedirectUrl, Scope, TokenResponse,
};
use ureq::Agent;

use super::answer::Listener;
use crate::release::Stopped;
use crate::web;

const MOST: u64 = 1 << 20;

/// Whoever knows who the players are.
pub struct Provider {
    about: CoreProviderMetadata,
    client_id: ClientId,
    agent: Agent,
}

/// What the server believes. It checks all of it, so nobody does here.
pub struct Proof {
    pub id_token: String,
    pub nonce: String,
}

fn ask(agent: &Agent, request: HttpRequest) -> Result<HttpResponse, ureq::Error> {
    let (head, mut body) = agent.run(request)?.into_parts();
    let body = body.with_config().limit(MOST).read_to_vec()?;
    Ok(HttpResponse::from_parts(head, body))
}

impl Provider {
    pub fn find(issuer: &str, client_id: &str) -> Result<Self> {
        let agent = web::agent(issuer, web::LAUNCHER, 0);
        let issuer = IssuerUrl::new(issuer.into())?;
        let about = CoreProviderMetadata::discover(&issuer, &|request| ask(&agent, request));
        Ok(Self {
            about: about.context("Where one signs in could not be reached")?,
            client_id: ClientId::new(client_id.into()),
            agent,
        })
    }

    /// `show` opens an address in the browser. Then it waits until somebody has signed in there.
    pub fn sign_in(
        &self,
        ports: &[u16],
        show: impl FnOnce(&str) -> Result<()>,
        cancel: &AtomicBool,
    ) -> Result<Proof, Stopped> {
        let listener = Listener::open(ports)?;
        let client =
            CoreClient::from_provider_metadata(self.about.clone(), self.client_id.clone(), None)
                .set_redirect_uri(RedirectUrl::new(listener.address.clone())?);
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let (url, state, nonce) = client
            .authorize_url(
                CoreAuthenticationFlow::AuthorizationCode,
                CsrfToken::new_random,
                Nonce::new_random,
            )
            // `openid` is always asked for. This one is for the name.
            .add_scope(Scope::new("profile".into()))
            .set_pkce_challenge(challenge)
            .url();
        show(url.as_str())?;
        let code = listener.code(state.secret(), self.about.issuer(), cancel)?;
        let answer = client
            .exchange_code(AuthorizationCode::new(code))?
            .set_pkce_verifier(verifier)
            .request(&|request| ask(&self.agent, request));
        let answer =
            answer.map_err(|error| anyhow!("{error:?}").context("Signing in has failed"))?;
        let token = answer.id_token();
        let token = token.context("The provider does not say who it was")?;
        Ok(Proof {
            id_token: token.to_string(),
            nonce: nonce.secret().clone(),
        })
    }
}
