<h1 align="center">Tekla Structures - Steel and Concrete BIM Detailing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-e11d48?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Tekla Structures - steel detailing, concrete detailing, BIM coordination, clash checking</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tekla Structures on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Open Install Guide</h2>

<p align="center">
  <a href="https://daniellelab02.github.io/tekla-structures/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Tekla Structures

Tekla Structures is Trimble's BIM application for modeling and detailing steel and concrete structures on Windows. It produces model-based drawings, manages clash checking across disciplines, and shares coordinated project data between detailing teams and fabricators.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1909 or later) | Windows 11 64-bit |
| CPU | Intel Core i5, 2.4 GHz | Intel Core i7 or Xeon, 3.0 GHz+ |
| RAM | 16 GB | 32 GB or more |
| GPU | DirectX 11 compatible, 2 GB VRAM | Dedicated GPU, 4 GB+ VRAM |
| Storage | 20 GB free SSD space | 50 GB free NVMe SSD |
| Network | 10 Mbps for license and model sharing | 100 Mbps for Tekla Model Sharing |

## Recipes

### Recipe 1: Create a new steel model from a template

Start a project with the correct units, environment, and firm folder inherited.
​
1. Open Tekla Structures and click **New** on the start screen.
2. Select the **Steel Detailing** template and pick the environment matching your region.
3. Choose the model folder location, then click **OK**.
4. Save with **Ctrl+S** and confirm the model name appears in the title bar.

**Gotcha:** Switching environment after creation will not convert existing unit settings, so pick the correct one up front.

### Recipe 2: Run a clash check between reference models

Find physical collisions between your detailing and a linked MEP or architectural model.

1. Insert the reference model via **File > Reference Models** and confirm it is attached.
2. Open **Manage > Clash Check Manager** and click **New** to define a clash set.
3. Add your model objects and the reference objects, then set the tolerance.
4. Click **Run Check** and review the list, filtering by collision type.
​
**Gotcha:** Clash checking ignores objects on hidden or filtered layers, so unfilter the view before running the check.

### Recipe 3: Generate drawings from model objects

Produce GA or fabrication drawings tied directly to selected parts and assemblies.

1. Select the assemblies in the model view.
2. Go to **Drawings & Reports > Create Drawings > Assembly Drawing**.
3. Choose the drawing layout, then click **Create**.
4. Open the drawing and adjust views with **Drawing > Properties**.

**Gotcha:** Drawing properties inherit from the model folder's saved settings, so confirm the layout before bulk creation.

### Recipe 4: Detailing a concrete beam with rebar

Place reinforcement and verify cover in a concrete member.

1. Open the **Concrete** tab and select **Create Rebar Set**.
2. Pick the beam face and set bar size, spacing, and cover in the properties dialog.
3. Use **Rebar Shape Catalog** to attach end hooks or bends.
4. Run **Check Cover Thickness** from the context menu.

**Gotcha:** Rebar sets reference the concrete part's geometry, so editing the part after placement can invalidate bar positions.

### Recipe 5: Share the model with the project team

Publish modeling changes to collaborators through Tekla Model Sharing.

1. Open the shared model and sign in with your Trimble ID.
2. Click **Share > Start Sharing** and set the model's sharing permissions.
3. Use **Read In** to receive remote changes and **Write Out** to publish yours.
4. Review the read-in log for any conflicts before continuing work.

**Gotcha:** Write Out fails if the model has unread incoming changes, so read in fully before writing out.

### Recipe 6: Export an IFC model for coordination

Hand off a neutral BIM file that other disciplines can consume.

1. Go to **File > Export > IFC**.
2. Select the IFC version (IFC4 is typical) and choose the export settings file.
3. Define the export scope via a filter and set the coordinate system.
4. Click **Export** and verify the output in the log window.

**Gotcha:** Object property sets depend on the chosen export settings file, so test the result in a viewer before delivery.

## FAQ

### How do I move a Tekla Structures license between computers?

Use the Tekla License Administration tool to return the license to the server before deactivating on the old machine, then reactivate on the new one.

### Can Tekla Structures models be opened in other BIM software?

Yes. Export to IFC or use Tekla Model Sharing and the open BIM workflows to exchange geometry and properties with Revit, Solibri, and similar tools.

### How do I fix a drawing that shows outdated parts?

Regenerate the drawing with **Drawing > Refresh** or reopen it after reading in model changes. Stale drawings usually mean the model was edited without a refresh.

### What file types does Tekla Structures use for models?

Models are stored as a folder of files including the .db1 model database. Share or back up the whole folder, not individual files.

## Notes
​
Tekla Structures is a registered trademark of Trimble Solutions Corporation. Windows is a trademark of Microsoft Corporation. This page is informational and not affiliated with or endorsed by Trimble. Feature names and menu paths may differ between Tekla Structures versions.

<!-- m:5f8aa4cb32 -->
