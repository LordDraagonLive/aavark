# Synthetic policy, not product rules.
package fixture

import rego.v1

default allow := false

allow if {
    input.has_grant
    input.request_scope != ""
    input.request_scope == input.grant_scope
    input.actor == input.grant_actor
    input.action == input.grant_action
    input.target == input.grant_target
    not input.revoked
    input.now < input.expires_at
}
