# DESIGN

## Client

### Startup Client Side

> On Connected

- Spawn Space
- Spawn Planets
- Spawn Stars
- Spawn Space Station/ Mothership

### Gameplay Client Side

> On Server Tick Update

- Spawn Spaceship From Base Request
- Spawn Projectiles Request
- Move Ship Request

## Server

### Startup Server Side

- Initialise Game World
  - Provide Transform Information

### Gameplay Server Side

- Economy For Each Player
  - 500 Units
  - +10 Base
- Transform Updates
- Despawn Projectiles 
  - On Impact
  - Time Limit Reached
- Despawn Spaceship When Destroyed
