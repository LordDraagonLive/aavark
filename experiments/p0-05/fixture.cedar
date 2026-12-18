// Synthetic policy, not product rules.
permit(principal, action, resource) when {
    context.has_grant && context.request_scope != "" &&
    context.request_scope == context.grant_scope &&
    principal == context.grant_actor && action == context.grant_action &&
    resource == context.grant_target && !context.revoked &&
    context.now < context.expires_at
};
