// Very basic prototype of asset loading system

use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{self, BufReader},
    ops::Deref,
    path::{Path, PathBuf},
    time::Instant
};

use futures_lite::future;
use serde::de::DeserializeOwned;
use thiserror::Error;
use walkdir::WalkDir;

use starflow_render::{
    Renderer,
    asset::{
        RenderAssetError, RenderAssetKey, RenderAssetKind, RenderAssetLoader,
        RenderAssetTag, RenderAssets,
        def::{
            BindGroupLayoutDef, ComputePipelineDef, PipelineLayoutDef, RenderAssetDef,
            RenderPipelineDef, ShaderDef
        }
    }
};
use starflow_utils::{collections::HasRegistry, default};
use starflow_window::Window;

use crate::ClientAppError;


pub fn intialize_renderer(window: &Window) -> Result<Renderer, ClientAppError> {
    let mut renderer =
        future::block_on(Renderer::try_new(default(), window.deref().clone()))?;
    load_render_assets(renderer.asset_loader())?;
    Ok(renderer)
}

fn load_render_assets(mut loader: RenderAssetLoader<'_>) -> Result<(), ClientAppError> {
    let asset_root = std::env::current_dir()
        .map_err(|_| AssetLoadError::Root)?
        .join("assets");

    let started = Instant::now();
    tracing::info!(root = %asset_root.display(), "Loading render assets");

    load_shader_dir(&mut loader, asset_root.join("shaders"))?;
    load_ron_dir::<BindGroupLayoutDef>(
        &mut loader,
        asset_root.join("bind_group_layouts")
    )?;

    let pipelines_root = asset_root.join("pipelines");
    load_ron_dir::<PipelineLayoutDef>(&mut loader, pipelines_root.join("layouts"))?;
    load_ron_dir::<RenderPipelineDef>(&mut loader, pipelines_root.join("render"))?;
    load_ron_dir::<ComputePipelineDef>(&mut loader, pipelines_root.join("compute"))?;

    tracing::info!(
        elapsed = ?started.elapsed(),
        "Finished loading render assets"
    );

    Ok(())
}


fn load_shader_dir(
    loader: &mut RenderAssetLoader<'_>,
    directory: impl AsRef<Path>
) -> Result<(), AssetLoadError> {
    let directory = directory.as_ref();
    let files = collect_files(directory, "wgsl")?;

    tracing::info!(
        kind = %RenderAssetKind::Shader,
        count = %files.len(),
        "Loading asset category"
    );

    for path in files {
        let key = path_to_key(directory, &path)?;

        let source =
            fs::read_to_string(&path).map_err(|source| AssetLoadError::Read {
                path: path.clone(),
                source
            })?;

        let definition = ShaderDef { source };

        loader.load(key, &definition)?;
        tracing::debug!(path = %path.display(), "Loaded asset");
    }

    Ok(())
}

fn load_ron_dir<D: RenderAssetDef>(
    loader: &mut RenderAssetLoader<'_>,
    directory: impl AsRef<Path>
) -> Result<(), AssetLoadError>
where
    D: DeserializeOwned,
    RenderAssets: HasRegistry<D::Tag>
{
    let directory = directory.as_ref();
    let files = collect_files(directory, "ron")?;

    tracing::info!(
        kind = %D::Tag::KIND,
        count = %files.len(),
        "Loading asset category"
    );

    for path in files {
        let file = File::open(&path).map_err(|e| AssetLoadError::Read {
            path: path.clone(),
            source: e
        })?;
        let definition: D = ron::de::from_reader(BufReader::new(file)).map_err(|e| {
            AssetLoadError::Parse {
                path: path.clone(),
                source: e
            }
        })?;
        let key = path_to_key(directory, &path)?;
        loader.load(key, &definition)?;
        tracing::debug!(path = %path.display(), "Loaded asset");
    }

    Ok(())
}

fn collect_files(
    directory: &Path,
    extension: &str
) -> Result<Vec<PathBuf>, AssetLoadError> {
    let mut contents = Vec::new();

    if !directory.exists() {
        return Ok(contents);
    }

    for entry in WalkDir::new(directory) {
        let entry = entry.map_err(|e| AssetLoadError::TraverseDir {
            dir: directory.into(),
            source: e
        })?;

        let path = entry.path();
        if entry.file_type().is_file()
            && path.extension().and_then(OsStr::to_str) == Some(extension)
        {
            contents.push(path.into());
        }
    }

    Ok(contents)
}


fn path_to_key(root: &Path, path: &Path) -> Result<RenderAssetKey, AssetLoadError> {
    let key = path
        .strip_prefix(root)
        .map_err(|_| AssetLoadError::InvalidPath(path.into()))?
        .with_extension("")
        .to_str()
        .ok_or_else(|| AssetLoadError::InvalidPath(path.into()))?
        .replace('\\', "/");
    Ok(key.into())
}


// TODO: Consider to collect all errors instead of stopping on the first one
#[derive(Error, Debug)]
pub enum AssetLoadError {
    #[error("Failed to access asset root directory")]
    Root,

    #[error("Failed to traverse asset directory {dir}")]
    TraverseDir {
        dir: PathBuf,
        #[source]
        source: walkdir::Error
    },

    #[error("Invalid or non-UTF-8 asset path: `{0}`")]
    InvalidPath(PathBuf),

    #[error("Failed to read asset `{path}`: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error
    },

    #[error("Failed to parse asset `{path}`: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: ron::de::SpannedError
    },

    #[error(transparent)]
    Render(#[from] RenderAssetError)
}
