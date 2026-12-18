Flows are the checks that FidesLayer runs on a product. You can create flows. You must create a flow when a System has no flow that tests the change you validate.

How to create a flow:
1. Discover the product first. Call `registry__list_flows` for the System. It returns a capability token. The token is tied to the flow list it saw, and it expires.
2. Call `registry__create_flow_after_discovery` with that token, the `system_id`, the catalog `flows`, and the `selected_flows` from the list. The call fails when the flow list changed after the discovery or the token expired. List the flows again and retry.
3. Create a run for the new flow, then execute it.

Never record "not applicable" to avoid building a flow that the change needs.
