# frozen_string_literal: true

require_relative 'lib/rlearning_ruby/version'

Gem::Specification.new do |spec|
  spec.name = 'rlearning_ruby'
  spec.version = RLearningRuby::VERSION
  spec.authors = ['RLearningRuby Contributors']
  spec.summary = 'Reinforcement learning primitives for NeuralRuby'
  spec.homepage = 'https://github.com/InzLukaszFuszara/RLearningRuby'
  spec.license = 'GPL-3.0-only'
  spec.required_ruby_version = '>= 3.3'
  spec.files = Dir['lib/**/*.rb', 'ext/**/*.rb', 'ext/**/*.rs', 'ext/**/Cargo.toml',
                   'crates/**/*.rs', 'crates/**/Cargo.toml', 'Cargo.toml', 'Cargo.lock', 'LICENSES/*', 'README.md']
  spec.require_paths = ['lib']
  spec.extensions = ['ext/rlearning_ruby/extconf.rb']
  spec.add_dependency 'rb_sys', '~> 0.9'
  spec.metadata['rubygems_mfa_required'] = 'true'
end
