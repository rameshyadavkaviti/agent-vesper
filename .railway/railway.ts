import { defineRailway, project, service } from "railway/iac";

export default defineRailway(() => {
  const web = service("agent-vesper", {
    healthcheck: "/health",
  });

  return project("agent-vesper", { resources: [web] });
});
