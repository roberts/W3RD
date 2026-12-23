#[path = "support.rs"]
mod support;

use app::actions::{applications, tenancy};
use app::models::{
    Application, ApplicationForm, ApplicationStatus, InvitationRole, JoinOffer, Team, TeamRoleName, TeamType, Tenant,
    User,
};
use app::support::tenancy::TenantType;
use laravel::auth::social;
use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use support::{team_for, user, work_in};

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

async fn operator() -> laravel::Result<User> {
    tenancy::ensure_setup().await?;
    Ok(User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap())
}

async fn tenant_for(team: &Team, name: &str, slug: &str, tenant_type: TenantType) -> laravel::Result<Tenant> {
    create!(Tenant {
        team_id: team.id,
        name: name.to_owned(),
        slug: slug.to_owned(),
        tenant_type: tenant_type,
        domain: Some(format!("{slug}.example")),
    })
    .await
}

async fn approved(
    team: &Team,
    tenant: &Tenant,
    email: &str,
    tenant_type: TenantType,
) -> laravel::Result<(Application, JoinOffer)> {
    let application = create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: email.to_owned(),
        applicant_name: "Ada".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: ApplicationStatus::Approved,
        tenant_type_at_approval: Some(tenant_type),
        x_username: Some("not-the-account".to_owned()),
    })
    .await?;
    let offer = create!(JoinOffer {
        application_id: Some(application.id),
        expires_at: laravel::now().plus(7.days()),
    })
    .await?;
    Ok((application, offer))
}

async fn open_roles(person: &User, team_id: i64) -> laravel::Result<u64> {
    db::table("model_has_roles")
        .filter(
            col("team_id").eq(team_id)
                & col("model_id").eq(i64::try_from(person.id).unwrap())
                & col("model_type").eq("user")
                & col("deleted_at").is_null(),
        )
        .count()
        .await
}

async fn callback_user(
    app: &laravel::Application,
    offer: &JoinOffer,
    provider_id: &str,
    email: &str,
    x_email: Option<&str>,
) -> laravel::Result<User> {
    let url = applications::join_url(offer)?;
    let mut profile = social::User::fake(provider_id).name("From X");
    if let Some(x_email) = x_email {
        profile = profile.verified_email(x_email);
    }
    let social = social::fake().with("x", profile);
    let page = app.get(&url).await;
    page.assert_ok().assert_dont_see_html("type=\"password\"");
    let started = app.post(&url).with_cookies_from(&page).await;
    started.assert_redirect().assert_session_has("join_offer_id", offer.id);
    app.get("/auth/x/callback")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/admin/join-offer-completions");
    drop(social);
    Ok(User::query().filter(User::email.eq(email)).first().await?.unwrap())
}

#[laravel::test]
async fn a_new_x_account_joins_with_the_application_email(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?;
    let (application, offer) = approved(&team, &tenant, "ada@x.test", TenantType::Member).await?;

    let url = applications::join_url(&offer)?;
    app.get(&url)
        .await
        .assert_ok()
        .assert_see("North Wind")
        .assert_see("north-wind")
        .assert_see("Quiet Brand");
    app.get("/register").await.assert_not_found();
    app.post("/login")
        .form(fields(&[("email", "ada@x.test"), ("password", "secret")]))
        .await
        .assert_status(405);

    let created = callback_user(&app, &offer, "x-ada", "ada@x.test", Some("someone-else@x.test")).await?;
    assert_eq!(created.email, "ada@x.test");
    assert_eq!(created.provider.as_deref(), Some("x"));
    assert_eq!(created.provider_id.as_deref(), Some("x-ada"));
    assert!(
        User::query()
            .filter(User::email.eq("someone-else@x.test"))
            .first()
            .await?
            .is_none()
    );
    assert_ne!(created.name, "not-the-account");

    app.post("/admin/join-offer-completions")
        .acting_as(&created)
        .with_session(json!({ "join_offer_id": offer.id }))
        .await
        .assert_ok()
        .assert_see("The member role was added.")
        .assert_see("You joined North Wind.")
        .assert_session_missing("current_team_id")
        .assert_dont_see_html("type=\"password\"");

    let joined = Application::query().find(application.id).await?.unwrap();
    assert_eq!(joined.status, ApplicationStatus::Joined);
    assert!(joined.joined_at.is_some());
    assert_eq!(tenancy::live_role(&created, team.id).await?, Some(TeamRoleName::Member));
    assert_eq!(open_roles(&created, team.id).await?, 1);
    assert!(JoinOffer::query().find(offer.id).await?.unwrap().consumed_at.is_some());

    let (quiet, none_email) = approved(&team, &tenant, "bea@x.test", TenantType::Member).await?;
    let bea = callback_user(&app, &none_email, "x-bea", "bea@x.test", None).await?;
    assert_eq!(bea.email, "bea@x.test");
    assert_eq!(quiet.email, "bea@x.test");

    Ok(())
}

#[laravel::test]
async fn a_founding_join_creates_one_team_and_the_next_offer_does_not(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Founding).await?;
    let (application, offer) = approved(&team, &tenant, "ada@x.test", TenantType::Founding).await?;
    let created = callback_user(&app, &offer, "x-founder", "ada@x.test", Some("other@x.test")).await?;

    app.post("/admin/join-offer-completions")
        .acting_as(&created)
        .with_session(json!({ "join_offer_id": offer.id }))
        .form(fields(&[("name", "Quiet Wind"), ("slug", "quiet-wind")]))
        .await
        .assert_ok()
        .assert_see("Your team was created.")
        .assert_dont_see_html("type=\"password\"");

    let founded = Team::query()
        .filter(Team::source_tenant_id.eq(tenant.id) & Team::chairman_id.eq(i64::try_from(created.id).unwrap()))
        .first()
        .await?
        .unwrap();
    assert_eq!(founded.team_type, TeamType::Founded);
    assert_eq!(
        tenancy::live_role(&created, founded.id).await?,
        Some(TeamRoleName::Director)
    );
    assert!(tenancy::live_role(&created, team.id).await?.is_none());
    assert_eq!(Tenant::query().filter(Tenant::team_id.eq(founded.id)).count().await?, 0);
    assert_eq!(
        Application::query().find(application.id).await?.unwrap().status,
        ApplicationStatus::Joined
    );

    let (again, second) = approved(&team, &tenant, "ada@x.test", TenantType::Founding).await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&created)
        .with_session(json!({ "join_offer_id": second.id, "current_team_id": founded.id }))
        .form(fields(&[("name", "Second Wind"), ("slug", "second-wind")]))
        .await
        .assert_ok()
        .assert_see("No second team was created.");
    assert_eq!(
        Team::query()
            .filter(Team::source_tenant_id.eq(tenant.id))
            .count()
            .await?,
        1
    );
    assert_eq!(
        Application::query().find(again.id).await?.unwrap().status,
        ApplicationStatus::Joined
    );
    assert!(JoinOffer::query().find(second.id).await?.unwrap().consumed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_existing_person_keeps_their_email_and_one_role(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?;
    let member = user().await?;
    let elsewhere = team_for(&member, "South Wind", "south-wind").await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&member, invitation.id, &tenancy::Memory::new(Some(elsewhere.id))).await?;
    let kept_email = member.email.clone();
    let (application, offer) = approved(&team, &tenant, "ada@x.test", TenantType::Member).await?;

    app.post("/admin/join-offer-completions")
        .acting_as(&member)
        .with_session(json!({ "join_offer_id": offer.id, "current_team_id": elsewhere.id }))
        .await
        .assert_ok()
        .assert_see("You already belong to this team.")
        .assert_see("You joined North Wind.")
        .assert_session_missing("current_team_id");
    assert_eq!(User::query().find(member.id).await?.unwrap().email, kept_email);
    assert_eq!(tenancy::live_role(&member, team.id).await?, Some(TeamRoleName::Member));
    assert_eq!(
        tenancy::live_role(&member, elsewhere.id).await?,
        Some(TeamRoleName::Director)
    );
    assert_eq!(open_roles(&member, team.id).await?, 1);
    assert_eq!(
        Application::query().find(application.id).await?.unwrap().status,
        ApplicationStatus::Joined
    );

    let intern = user().await?;
    work_in(team.id);
    let intern_invite = tenancy::invite(&owner, &team, intern.email.clone(), InvitationRole::Intern).await?;
    tenancy::accept_invitation(&intern, intern_invite.id, &tenancy::Memory::new(None)).await?;
    let (_, intern_offer) = approved(&team, &tenant, "intern@x.test", TenantType::Member).await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&intern)
        .with_session(json!({ "join_offer_id": intern_offer.id }))
        .await
        .assert_ok()
        .assert_see("The member role was added.");
    assert_eq!(tenancy::live_role(&intern, team.id).await?, Some(TeamRoleName::Member));
    assert_eq!(open_roles(&intern, team.id).await?, 1);

    let (second, second_offer) = approved(&team, &tenant, "intern@x.test", TenantType::Member).await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&intern)
        .with_session(json!({ "join_offer_id": second_offer.id, "current_team_id": team.id }))
        .await
        .assert_ok()
        .assert_see("You already belong to this team.");
    assert_eq!(open_roles(&intern, team.id).await?, 1);
    assert_eq!(
        Application::query().find(second.id).await?.unwrap().status,
        ApplicationStatus::Joined
    );

    Ok(())
}

#[laravel::test]
async fn the_stored_tenant_type_decides_the_join_after_the_tenant_changes(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let mut tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?;
    let (application, offer) = approved(&team, &tenant, "ada@x.test", TenantType::Member).await?;
    update!(tenant {
        tenant_type: TenantType::Founding
    })
    .await?;
    let person = user().await?;

    app.post("/admin/join-offer-completions")
        .acting_as(&person)
        .with_session(json!({ "join_offer_id": offer.id }))
        .await
        .assert_ok()
        .assert_see("The member role was added.");

    let stored = Application::query().find(application.id).await?.unwrap();
    assert_eq!(stored.tenant_type_at_approval, Some(TenantType::Member));
    assert_eq!(stored.status, ApplicationStatus::Joined);
    assert_eq!(tenancy::live_role(&person, team.id).await?, Some(TeamRoleName::Member));
    assert_eq!(
        Team::query()
            .filter(Team::chairman_id.eq(i64::try_from(person.id).unwrap()))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn a_paused_team_can_resume_an_unexpired_offer(app: laravel::Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?;
    let (application, offer) = approved(&team, &tenant, "ada@x.test", TenantType::Member).await?;
    let person = user().await?;
    work_in(team.id);
    let team = tenancy::pause_team(&operator, team).await?;

    app.post("/admin/join-offer-completions")
        .acting_as(&person)
        .with_session(json!({ "join_offer_id": offer.id }))
        .await
        .assert_ok()
        .assert_see("Applications for this period have ended. Check back later.");
    assert!(JoinOffer::query().find(offer.id).await?.unwrap().consumed_at.is_none());
    assert_eq!(
        Application::query().find(application.id).await?.unwrap().status,
        ApplicationStatus::Approved
    );

    work_in(team.id);
    tenancy::resume_team(&operator, team).await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&person)
        .with_session(json!({ "join_offer_id": offer.id }))
        .await
        .assert_ok()
        .assert_see("The member role was added.");
    assert!(JoinOffer::query().find(offer.id).await?.unwrap().consumed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_closed_team_or_tenant_stops_the_application_join(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?;
    let (application, offer) = approved(&team, &tenant, "ada@x.test", TenantType::Member).await?;
    let person = user().await?;
    work_in(team.id);
    tenancy::close_team(&owner, Team::query().find(team.id).await?.unwrap()).await?;

    app.post("/admin/join-offer-completions")
        .acting_as(&person)
        .with_session(json!({ "join_offer_id": offer.id }))
        .await
        .assert_ok()
        .assert_see("Applications for this period have ended. Check back later.");
    assert!(JoinOffer::query().find(offer.id).await?.unwrap().consumed_at.is_none());
    assert!(tenancy::live_role(&person, team.id).await?.is_none());
    assert_eq!(
        Application::query().find(application.id).await?.unwrap().status,
        ApplicationStatus::Approved
    );

    let other = user().await?;
    let other_team = team_for(&other, "South Wind", "south-wind").await?;
    let other_tenant = tenant_for(&other_team, "South Brand", "south-brand", TenantType::Member).await?;
    let (other_application, other_offer) =
        approved(&other_team, &other_tenant, "bea@x.test", TenantType::Member).await?;
    work_in(other_team.id);
    tenancy::close_tenant(&other, other_tenant).await?;

    app.post("/admin/join-offer-completions")
        .acting_as(&person)
        .with_session(json!({ "join_offer_id": other_offer.id }))
        .await
        .assert_ok()
        .assert_see("Applications for this period have ended. Check back later.");
    assert!(
        JoinOffer::query()
            .find(other_offer.id)
            .await?
            .unwrap()
            .consumed_at
            .is_none()
    );
    assert_eq!(
        Application::query().find(other_application.id).await?.unwrap().status,
        ApplicationStatus::Approved
    );

    Ok(())
}

#[laravel::test]
async fn a_bad_or_spent_link_creates_no_account(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?;
    let before = User::query().count().await?;
    let (_, offer) = approved(&team, &tenant, "ada@x.test", TenantType::Member).await?;
    let url = applications::join_url(&offer)?;

    let tampered = url.replacen("signature=", "signature=x", 1);
    app.get(&tampered).await.assert_forbidden();
    assert_eq!(User::query().count().await?, before);

    let mut replaced = JoinOffer::query().find(offer.id).await?.unwrap();
    update!(replaced {
        replaced_at: laravel::now()
    })
    .await?;
    app.get(&url)
        .await
        .assert_ok()
        .assert_see("A new approval is required.")
        .assert_dont_see("Quiet Brand");
    assert_eq!(User::query().count().await?, before);

    let (_, consumed_offer) = approved(&team, &tenant, "bea@x.test", TenantType::Member).await?;
    let consumed_url = applications::join_url(&consumed_offer)?;
    let mut consumed = JoinOffer::query().find(consumed_offer.id).await?.unwrap();
    update!(consumed {
        consumed_at: laravel::now()
    })
    .await?;
    app.get(&consumed_url)
        .await
        .assert_ok()
        .assert_see("A new approval is required.");

    let (_, missing) = approved(&team, &tenant, "cara@x.test", TenantType::Member).await?;
    let missing_url = applications::join_url(&missing)?;
    db::table("join_offers")
        .filter(col("id").eq(missing.id))
        .delete()
        .await?;
    app.get(&missing_url).await.assert_not_found();
    assert_eq!(User::query().count().await?, before);

    let (_, expired) = approved(&team, &tenant, "dora@x.test", TenantType::Member).await?;
    let expired_url = applications::join_url(&expired)?;
    app.travel(8.days());
    app.get(&expired_url).await.assert_forbidden();
    assert_eq!(User::query().count().await?, before);

    let (_, denied) = approved(&team, &tenant, "eda@x.test", TenantType::Member).await?;
    let social = social::fake().denied("x");
    app.get("/auth/x/callback")
        .with_session(json!({ "join_offer_id": denied.id }))
        .await
        .assert_redirect_to("/login");
    drop(social);
    assert!(JoinOffer::query().find(denied.id).await?.unwrap().consumed_at.is_none());
    assert_eq!(User::query().count().await?, before);

    Ok(())
}

#[laravel::test]
async fn working_in_one_team_stays_put_when_another_team_is_joined(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let home = team_for(&owner, "North Wind", "north-wind").await?;
    let other_owner = user().await?;
    let away = team_for(&other_owner, "South Wind", "south-wind").await?;
    let member_tenant = tenant_for(&away, "South Brand", "south-brand", TenantType::Member).await?;
    let founding_tenant = tenant_for(&away, "Found Brand", "found-brand", TenantType::Founding).await?;
    let (_, member_offer) = approved(&away, &member_tenant, "ada@x.test", TenantType::Member).await?;
    let (_, founding_offer) = approved(&away, &founding_tenant, "bea@x.test", TenantType::Founding).await?;

    app.post("/admin/join-offer-completions")
        .acting_as(&owner)
        .with_session(json!({ "join_offer_id": member_offer.id, "current_team_id": home.id }))
        .await
        .assert_ok()
        .assert_see("The member role was added.")
        .assert_see("You joined South Wind.")
        .assert_session_missing("current_team_id");
    assert_eq!(tenancy::live_role(&owner, away.id).await?, Some(TeamRoleName::Member));
    assert_eq!(tenancy::live_role(&owner, home.id).await?, Some(TeamRoleName::Director));
    assert_eq!(User::query().filter(User::email.eq(&owner.email)).count().await?, 1);

    let founder = user().await?;
    let founder_home = team_for(&founder, "Home Wind", "home-wind").await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&founder)
        .with_session(json!({ "join_offer_id": founding_offer.id, "current_team_id": founder_home.id }))
        .form(fields(&[("name", "Found Wind"), ("slug", "found-wind")]))
        .await
        .assert_ok()
        .assert_see("Your team was created.")
        .assert_see("You joined South Wind.")
        .assert_session_missing("current_team_id");
    let founded = Team::query()
        .filter(Team::slug.eq("found-wind"))
        .first()
        .await?
        .unwrap();
    assert_eq!(Tenant::query().filter(Tenant::team_id.eq(founded.id)).count().await?, 0);
    assert!(tenancy::live_role(&founder, away.id).await?.is_none());
    assert_eq!(
        tenancy::live_role(&founder, founded.id).await?,
        Some(TeamRoleName::Director)
    );

    let newcomer = user().await?;
    let (_, fresh) = approved(&away, &member_tenant, "cara@x.test", TenantType::Member).await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&newcomer)
        .with_session(json!({ "join_offer_id": fresh.id }))
        .await
        .assert_ok()
        .assert_see("The member role was added.")
        .assert_see("You joined South Wind.")
        .assert_session_missing("current_team_id");

    Ok(())
}

#[laravel::test]
async fn an_invitation_joins_on_the_same_page(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    work_in(team.id);
    let mail = laravel::mail::fake();
    let invitation = tenancy::invite(&owner, &team, "invited@x.test".to_owned(), InvitationRole::Member).await?;
    let offer = JoinOffer::query()
        .filter(JoinOffer::invitation_id.eq(invitation.id))
        .first()
        .await?
        .unwrap();
    assert!(offer.application_id.is_none());
    mail.assert_queued_where::<app::mail::team_invitation::TeamInvitation>(|email| {
        email.html().unwrap_or("").contains("/join-offers/") && email.html().unwrap_or("").contains("North Wind")
    });
    drop(mail);

    let (_, application_offer) = approved(
        &team,
        &tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?,
        "ada@x.test",
        TenantType::Member,
    )
    .await?;
    assert!(JoinOffer::query().find(offer.id).await?.unwrap().replaced_at.is_none());
    assert!(
        JoinOffer::query()
            .find(application_offer.id)
            .await?
            .unwrap()
            .replaced_at
            .is_none()
    );

    let url = applications::join_url(&offer)?;
    app.get(&url)
        .await
        .assert_ok()
        .assert_see("North Wind")
        .assert_see("north-wind")
        .assert_see("member")
        .assert_dont_see_html("type=\"password\"");
    let created = callback_user(&app, &offer, "x-invited", "invited@x.test", Some("other@x.test")).await?;
    assert_eq!(created.email, "invited@x.test");
    app.post("/admin/join-offer-completions")
        .acting_as(&created)
        .with_session(json!({ "join_offer_id": offer.id }))
        .await
        .assert_ok()
        .assert_see("You joined this team as member.");
    assert_eq!(tenancy::live_role(&created, team.id).await?, Some(TeamRoleName::Member));
    assert_eq!(
        Team::query()
            .filter(Team::chairman_id.eq(i64::try_from(created.id).unwrap()))
            .count()
            .await?,
        0
    );

    let intern_invite = tenancy::invite(&owner, &team, "intern@x.test".to_owned(), InvitationRole::Intern).await?;
    let intern_offer = JoinOffer::query()
        .filter(JoinOffer::invitation_id.eq(intern_invite.id))
        .first()
        .await?
        .unwrap();
    work_in(team.id);
    let intern = callback_user(&app, &intern_offer, "x-intern", "intern@x.test", None).await?;
    assert_eq!(intern.email, "intern@x.test");
    app.post("/admin/join-offer-completions")
        .acting_as(&intern)
        .with_session(json!({ "join_offer_id": intern_offer.id }))
        .await
        .assert_ok()
        .assert_see("You joined this team as intern.");
    assert_eq!(tenancy::live_role(&intern, team.id).await?, Some(TeamRoleName::Intern));

    let operator = operator().await?;
    let paused = team_for(&owner, "Paused Wind", "paused-wind").await?;
    work_in(paused.id);
    let paused_invite = tenancy::invite(&owner, &paused, "paused@x.test".to_owned(), InvitationRole::Member).await?;
    let paused_offer = JoinOffer::query()
        .filter(JoinOffer::invitation_id.eq(paused_invite.id))
        .first()
        .await?
        .unwrap();
    tenancy::pause_team(&operator, paused.clone()).await?;
    let paused_user = user().await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&paused_user)
        .with_session(json!({ "join_offer_id": paused_offer.id }))
        .await
        .assert_ok()
        .assert_see("You joined this team as member.");
    assert_eq!(
        tenancy::live_role(&paused_user, paused.id).await?,
        Some(TeamRoleName::Member)
    );
    assert!(
        JoinOffer::query()
            .find(paused_offer.id)
            .await?
            .unwrap()
            .consumed_at
            .is_some()
    );

    let closed = team_for(&owner, "Closed Wind", "closed-wind").await?;
    work_in(closed.id);
    let closed_invite = tenancy::invite(&owner, &closed, "closed@x.test".to_owned(), InvitationRole::Member).await?;
    let closed_offer = JoinOffer::query()
        .filter(JoinOffer::invitation_id.eq(closed_invite.id))
        .first()
        .await?
        .unwrap();
    tenancy::close_team(&owner, closed.clone()).await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&paused_user)
        .with_session(json!({ "join_offer_id": closed_offer.id }))
        .await
        .assert_ok()
        .assert_see("Applications for this period have ended. Check back later.");
    assert!(tenancy::live_role(&paused_user, closed.id).await?.is_none());
    assert!(
        JoinOffer::query()
            .find(closed_offer.id)
            .await?
            .unwrap()
            .consumed_at
            .is_none()
    );

    Ok(())
}
